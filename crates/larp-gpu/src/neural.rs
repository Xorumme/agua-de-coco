//! NVIDIA DLSS 5 neural rendering on the title's finished picture, at its own working size.
//!
//! Agua de Coco's stage for DLSS 5, in place of [`crate::nr`]'s own (which evaluates the upscaler's
//! output, before the tone curve, always at the output's size). `LARP_DLSS_NR_STAGE=upscaler` goes back.
//! From Agua de Coco 0.1.0's `dlss/nr.rs`, itself adapted from bangforyourbuck-sudo (VODKA #479,
//! 27e8bae), somacoder (#272), Git-Uzair, morphberry, Giuseppe Barchetta (HDR), Jx275 (resolution
//! scaling) and the Coroq contributors (lights, by way of Suspect 2.3.0). GPL-3.0-or-later.
//!
//! It runs at the title's present ([`present`], from `Host::present`), on the picture handed to the
//! display and before frame generation reads it. The interface the title lays over in planes of its own
//! stays out of it. The guides are the depth and motion copies taken at the upscaler dispatch
//! ([`crate::dlssfg::peek_for_neural`]); a present without them (a menu, a film) is shown as it is.
//!
//! - `neural/shader.hlsl` makes the "proxy" the model is shown: 16-bit float, display-encoded, at the working
//!   size ([`scale`]). HDR10 is brought to linear light over the paper white and pressed into range by
//!   one hue-keeping scalar.
//! - The model is evaluated on the proxy.
//! - A second pass lays the model's change on the picture, at the picture's size and in its encoding,
//!   into a texture of ours. The title's image is never written.

use std::any::Any;
use std::ffi::c_void;
use std::sync::atomic::{
    AtomicBool, AtomicU32, AtomicU64,
    Ordering::Relaxed,
};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_SAMPLE_DESC};
use windows::core::Interface;

use crate::dlss::{Map, Params, succeeded};
use crate::host::{Host, OwnRun, transition};
use crate::resource::HostTexture;

mod ahead;
pub(crate) use ahead::Beside;

const PROXY_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
const OUTPUT_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
/// What the model is shown and gives is kept in. In 8 bits a step of the darkest light is 0.045 nits at a
/// paper white of 150, so an HDR10 picture's darkest parts take the model's change in steps; half floats
/// (as Mandy (Leonida) gives them, GPL-3.0-or-later) have none. Halves by default;
/// `LARP_DLSS_NR_BITS=8` for the former ones.
fn proxy_format() -> DXGI_FORMAT {
    static FORMAT: std::sync::OnceLock<DXGI_FORMAT> = std::sync::OnceLock::new();
    *FORMAT.get_or_init(|| match std::env::var("LARP_DLSS_NR_BITS").as_deref().map(str::trim) {
        Ok("8") => DXGI_FORMAT_R8G8B8A8_UNORM,
        _ => DXGI_FORMAT_R16G16B16A16_FLOAT,
    })
}
/// HDR10: the most a pixel's light is raised by the model's change.
const MAX_RATIO: f32 = 2.0;
/// Evaluations NGX refuses in a row before this is given up.
const GIVE_UP_AFTER: u32 = 8;

static GIVEN_UP: OnceLock<String> = OnceLock::new();
static EVALUATED: AtomicU64 = AtomicU64::new(0);
static NO_INPUTS: AtomicU64 = AtomicU64::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static SCALE_SET: AtomicU32 = AtomicU32::new(0);

/// `LARP_DLSS_NR_STAGE`: `picture` (default) is this module, `upscaler` is [`crate::nr`]'s own place.
fn stage_is_picture(value: Option<&str>) -> bool {
    !value.is_some_and(|v| v.trim().eq_ignore_ascii_case("upscaler"))
}

/// Whether this module does DLSS 5 in this run (asked for at the start; it may still have given up).
pub(crate) fn chosen() -> bool {
    static CHOSEN: OnceLock<bool> = OnceLock::new();
    *CHOSEN.get_or_init(|| {
        crate::nr::wanted() && stage_is_picture(std::env::var("LARP_DLSS_NR_STAGE").ok().as_deref())
    })
}

/// Whether the window is to have a queue of its own, for frames shown without waiting for the next one's
/// draws ([`ahead`]).
pub(crate) fn wants_own_window_queue() -> bool {
    chosen() && ahead::asked()
}

/// What a present shows in place of the title's picture.
pub(crate) enum Enhanced {
    Picture(Arc<HostTexture>),
    /// Still with the model: to be laid on the window's buffer by [`lay`].
    Beside(Beside),
}

/// Whether the frame's depth and motion vectors are to be copied for this module.
pub(crate) fn wants_inputs() -> bool {
    chosen() && GIVEN_UP.get().is_none()
}

pub const SCALES: [f32; 4] = [1.0, 0.75, 0.5, 0.25];

fn nearest_scale(v: f32) -> f32 {
    SCALES.into_iter().min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs())).unwrap_or(1.0)
}

/// The start's scale: a percentage or a part (`LARP_DLSS_NR_SCALE`, `75`, `75%` or `0.75`).
fn parse_scale(value: Option<&str>) -> f32 {
    let Some(v) = value.and_then(|v| v.trim().trim_end_matches('%').parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0)
    else {
        return DEFAULT_SCALE;
    };
    nearest_scale(if v > 1.0 { v / 100.0 } else { v })
}

/// Agua de Coco: half, as the whole size does not hold 30 frames a second yet.
const DEFAULT_SCALE: f32 = 0.5;

/// Sets the model's working size, as a part of each side of the picture (`None`: the start's).
pub fn ask_scale(scale: Option<f64>) {
    let bits = scale.filter(|v| v.is_finite() && *v > 0.0).map_or(0, |v| nearest_scale(v as f32).to_bits());
    SCALE_SET.store(bits, Relaxed);
}

pub fn scale() -> f32 {
    match SCALE_SET.load(Relaxed) {
        0 => {
            static START: OnceLock<f32> = OnceLock::new();
            *START.get_or_init(|| parse_scale(std::env::var("LARP_DLSS_NR_SCALE").ok().as_deref()))
        }
        bits => f32::from_bits(bits),
    }
}

/// Whether the last frame shown went through the model.
pub(crate) fn working() -> bool {
    chosen() && ACTIVE.load(Relaxed)
}

/// Status for the settings screen; empty where this module is not in use.
pub fn status() -> String {
    if !chosen() {
        return String::new();
    }
    if let Some(why) = GIVEN_UP.get() {
        return format!("off for this run: {why}");
    }
    if ACTIVE.load(Relaxed) {
        format!("active at {:.0}% ({} frames)", scale() * 100.0, EVALUATED.load(Relaxed))
    } else {
        "waiting for the upscaler's depth and motion".to_owned()
    }
}

fn give_up(why: String) {
    ACTIVE.store(false, Relaxed);
    if GIVEN_UP.set(why.clone()).is_ok() {
        tracing::warn!("neural rendering (picture stage): off for the rest of the run: {why}");
    }
}

/// A choice applied once it has stood still for a moment: a slider passing by makes nothing again.
struct Debounced<T> {
    applied: T,
    pending: Option<(T, Instant)>,
}

impl<T: Copy + PartialEq> Debounced<T> {
    fn new(applied: T) -> Self {
        Self {
            applied,
            pending: None,
        }
    }

    fn update(&mut self, requested: T, now: Instant) -> T {
        const DEBOUNCE: Duration = Duration::from_millis(250);
        match self.pending {
            _ if requested == self.applied => self.pending = None,
            Some((value, since)) if value == requested => {
                if now.duration_since(since) >= DEBOUNCE {
                    self.applied = value;
                    self.pending = None;
                }
            }
            _ => self.pending = Some((requested, now)),
        }
        self.applied
    }
}

/// The model's working size for a picture of `size` at `scale`: even, and
/// at least 64 pixels a side (the picture's own size at a scale of 1).
fn work_size(size: [u32; 2], scale: f32) -> [u32; 2] {
    if scale >= 1.0 {
        return size;
    }
    let side = |v: u32| (((v as f32 * scale).round() as u32) & !1).clamp(64.min(v), v);
    [side(size[0]), side(size[1])]
}

/// How our passes read and write the title's picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Picture {
    /// HDR10: PQ over BT.2020.
    hdr: bool,
    /// The format our passes view the picture in.
    pub(crate) view: DXGI_FORMAT,
    /// That view decodes sRGB itself.
    srgb_view: bool,
    /// The resolved picture's format: the view's without sRGB (an
    /// unordered access view cannot be sRGB), and one a copy takes to the
    /// picture.
    store: DXGI_FORMAT,
}

/// The picture's resource format as our passes take it, where they can:
/// 8 or 10 bits a channel, and HDR10 (`hdr`, the swap chain's colour
/// space) only in 10 bits.
pub(crate) fn picture(resource: DXGI_FORMAT, hdr: bool) -> Option<Picture> {
    let (view, srgb_view) = match resource.0 {
        27 | 28 => (28, false),
        29 => (29, true),
        87 | 90 => (87, false),
        91 => (91, true),
        23 | 24 => (24, false),
        _ => return None,
    };
    if hdr && view != 24 {
        return None;
    }
    let store = match view {
        29 => 28,
        91 => 87,
        v => v,
    };
    Some(Picture {
        hdr,
        view: DXGI_FORMAT(view),
        srgb_view,
        store: DXGI_FORMAT(store),
    })
}

pub(crate) fn valid_surface(
    desc: &D3D12_RESOURCE_DESC,
    size: [u32; 2],
    format: DXGI_FORMAT,
    kind: Picture,
) -> bool {
    desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.Width == u64::from(size[0])
        && desc.Height == size[1]
        && size.into_iter().all(|side| side >= 64)
        && desc.MipLevels == 1
        && desc.DepthOrArraySize == 1
        && desc.SampleDesc.Count == 1
        && desc.SampleDesc.Quality == 0
        && desc.Flags.0 & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE.0 == 0
        && format == kind.store
}

fn usable(device: &ID3D12Device, format: DXGI_FORMAT, store: bool, sample: bool) -> bool {
    let mut support = D3D12_FEATURE_DATA_FORMAT_SUPPORT {
        Format: format,
        ..Default::default()
    };
    // SAFETY: a plain query into a struct of its size.
    let asked = unsafe {
        device.CheckFeatureSupport(
            D3D12_FEATURE_FORMAT_SUPPORT,
            (&raw mut support).cast(),
            size_of_val(&support) as u32,
        )
    };
    asked.is_ok()
        && support.Support1.0 & D3D12_FORMAT_SUPPORT1_SHADER_LOAD.0 != 0
        && (!sample || support.Support1.0 & D3D12_FORMAT_SUPPORT1_SHADER_SAMPLE.0 != 0)
        && (!store
            || (support.Support1.0 & D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW.0 != 0
                && support.Support2.0 & D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE.0 != 0))
}

/// A motion vector scale as the upscalers take it: 0 says none, which is 1.
fn scale_or_one(v: f32) -> f32 {
    if v == 0.0 { 1.0 } else { v }
}

/// The part of a guide texture the frame uses, within the texture: the
/// whole texture where the frame did not say (a size of 0).
fn guide_region(used: [u32; 2], texture: [u32; 2]) -> [u32; 2] {
    [
        if used[0] == 0 {
            texture[0]
        } else {
            used[0].min(texture[0])
        },
        if used[1] == 0 {
            texture[1]
        } else {
            used[1].min(texture[1])
        },
    ]
}

/// Our compute passes (`neural/shader.hlsl`): the root signature, the
/// pipeline and a ring of descriptors.
#[derive(Clone)]
struct Pass {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
}

const SHADER: &str = include_str!("neural/shader.hlsl");

/// The shader's constants, as its `Params`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Constants {
    mode: u32,
    hdr: u32,
    src_srgb: u32,
    same_size: u32,
    src: [u32; 2],
    work: [u32; 2],
    white: f32,
    max_ratio: f32,
    mix: f32,
    lights: f32,
    dark: f32,
}

/// The least of each channel of a light the model's change leaves, as a part.
const LIGHTS_KEPT: f32 = 0.95;

/// What the resolve keeps of a light the model darkens
/// (`LARP_DLSS_NR_LIGHTS`, 0 to 1; 0 or `off` keeps nothing). Read once.
fn lights() -> f32 {
    static KEPT: OnceLock<f32> = OnceLock::new();
    *KEPT.get_or_init(|| {
        let kept = lights_kept(std::env::var("LARP_DLSS_NR_LIGHTS").ok().as_deref());
        tracing::info!(kept, "neural rendering (picture stage): the least of a light left when the model darkens it (LARP_DLSS_NR_LIGHTS)");
        kept
    })
}

/// What an HDR10 picture keeps of its dark (`LARP_DLSS_NR_DARK`): 0 nothing, 1 what is darker than the model can
/// see, 2 (default) that and deep shade, which the model may raise by little; `columns` shows the picture without the
/// model, rule 1 and rule 2 in columns side by side, to measure. Read once.
fn dark() -> f32 {
    static KEPT: OnceLock<f32> = OnceLock::new();
    *KEPT.get_or_init(|| dark_kept(std::env::var("LARP_DLSS_NR_DARK").ok().as_deref()))
}

fn dark_kept(value: Option<&str>) -> f32 {
    match value.map(str::trim) {
        Some("0") => 0.0,
        Some("1") => 1.0,
        Some("columns") => 3.0,
        _ => 2.0,
    }
}

fn lights_kept(value: Option<&str>) -> f32 {
    match value.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("off") => 0.0,
        Some(v) => v.parse::<f32>().ok().filter(|v| v.is_finite()).map_or(LIGHTS_KEPT, |v| v.clamp(0.0, 1.0)),
        None => LIGHTS_KEPT,
    }
}

const CONSTANT_WORDS: u32 = (size_of::<Constants>() / 4) as u32;
const _: () = assert!(CONSTANT_WORDS == 13);

/// Descriptors a frame takes: three views read and one written, for each
/// of the two passes, and for the second one again on the colour without the interface.
const VIEWS_PER_FRAME: u32 = 12;
/// Frames whose descriptors are kept before they are written again: more
/// than lists of ours are ever in flight.
const VIEW_RING: u32 = 16;

impl Pass {
    fn new(device: &ID3D12Device) -> Result<Pass, String> {
        let ranges = [
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
                NumDescriptors: 3,
                BaseShaderRegister: 0,
                RegisterSpace: 0,
                OffsetInDescriptorsFromTableStart: 0,
            },
            D3D12_DESCRIPTOR_RANGE {
                RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_UAV,
                NumDescriptors: 1,
                BaseShaderRegister: 0,
                RegisterSpace: 0,
                OffsetInDescriptorsFromTableStart: 3,
            },
        ];
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0,
                        RegisterSpace: 0,
                        Num32BitValues: CONSTANT_WORDS,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: ranges.len() as u32,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            MaxLOD: f32::MAX,
            ShaderRegister: 0,
            RegisterSpace: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let code = crate::host::compile(
            SHADER,
            windows::core::s!("main"),
            windows::core::s!("cs_5_1"),
        )
        .map_err(|e| format!("its shader did not compile ({e})"))?;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        // SAFETY: the descriptions point at live parameters, ranges, sampler
        // and code; the blob's bytes are used before it is dropped.
        unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)
                .map_err(|e| format!("its root signature was refused ({e})"))?;
            let blob = blob.ok_or("no root signature blob")?;
            let bytes = std::slice::from_raw_parts(
                blob.GetBufferPointer().cast::<u8>(),
                blob.GetBufferSize(),
            );
            let root: ID3D12RootSignature = device
                .CreateRootSignature(0, bytes)
                .map_err(|e| format!("its root signature was not made ({e})"))?;
            let pipeline: ID3D12PipelineState = device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: code.as_ptr().cast(),
                        BytecodeLength: code.len(),
                    },
                    ..Default::default()
                })
                .map_err(|e| format!("its pipeline was not made ({e})"))?;
            let views: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: VIEWS_PER_FRAME * VIEW_RING,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .map_err(|e| format!("its descriptor heap was not made ({e})"))?;
            Ok(Pass {
                device: device.clone(),
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                root,
                pipeline,
                views,
            })
        }
    }

    /// Records one dispatch over `groups_of` pixels into `list`: `read` as
    /// t0 to t2 (none: a null view), `target` as u0, with `constants`.
    /// Descriptors from `slot` on are written: no list still to run may
    /// use them.
    ///
    /// # Safety
    /// An open list of ours; the resources live and in the states the
    /// views ask for until the list has run.
    unsafe fn dispatch(
        &self,
        list: &ID3D12GraphicsCommandList,
        slot: u32,
        read: [Option<(&ID3D12Resource, DXGI_FORMAT)>; 3],
        target: (&ID3D12Resource, DXGI_FORMAT),
        constants: &Constants,
        groups_of: [u32; 2],
    ) {
        let cpu = |at: u32| D3D12_CPU_DESCRIPTOR_HANDLE {
            ptr: self.cpu + ((slot + at) * self.step) as usize,
        };
        let srv = |format: DXGI_FORMAT| D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV {
                    MostDetailedMip: 0,
                    MipLevels: 1,
                    ..Default::default()
                },
            },
        };
        // SAFETY: the caller's.
        unsafe {
            for (at, view) in read.iter().enumerate() {
                let at = cpu(at as u32);
                match view {
                    Some((resource, format)) => {
                        self.device
                            .CreateShaderResourceView(*resource, Some(&srv(*format)), at)
                    }
                    None => self.device.CreateShaderResourceView(
                        None::<&ID3D12Resource>,
                        Some(&srv(proxy_format())),
                        at,
                    ),
                }
                crate::shows::wrote(
                    at,
                    view.map(|(r, _)| r),
                    "as a view of neural rendering's passes",
                );
            }
            let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: target.1,
                ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                    Texture2D: D3D12_TEX2D_UAV {
                        MipSlice: 0,
                        PlaneSlice: 0,
                    },
                },
            };
            self.device.CreateUnorderedAccessView(
                target.0,
                None::<&ID3D12Resource>,
                Some(&uav),
                cpu(3),
            );
            crate::shows::wrote(
                cpu(3),
                Some(target.0),
                "as the target of neural rendering's passes",
            );
            list.SetDescriptorHeaps(&[Some(self.views.clone())]);
            list.SetComputeRootSignature(&self.root);
            list.SetPipelineState(&self.pipeline);
            list.SetComputeRoot32BitConstants(0, CONSTANT_WORDS, (&raw const *constants).cast(), 0);
            list.SetComputeRootDescriptorTable(
                1,
                D3D12_GPU_DESCRIPTOR_HANDLE {
                    ptr: self.gpu + u64::from(slot * self.step),
                },
            );
            list.Dispatch(groups_of[0].div_ceil(8), groups_of[1].div_ceil(8), 1);
        }
    }
}

/// What the model is told of the look; every value can move while it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tuning {
    preset: u32,
    style: u32,
    /// The settings' intensity: how much of the model's change is laid on the picture.
    mix: f32,
    structure: f32,
    tone: f32,
    skin: f32,
    auto_mask: bool,
}

impl Tuning {
    fn current() -> Option<Tuning> {
        let l = crate::nr::look()?;
        Some(Tuning {
            preset: l.preset,
            style: l.style,
            mix: l.intensity,
            structure: l.structure,
            tone: l.tone,
            skin: l.skin,
            auto_mask: l.auto_mask,
        })
    }

    fn set(&self, map: &Map) {
        map.set_f32(c"DLSSNR.Intensity", 1.0);
        map.set_u32(c"DLSSNR.Style", self.style);
        map.set_f32(c"DLSSNR.LocalStructureStrength", self.structure);
        map.set_f32(c"DLSSNR.LocalToneStrength", self.tone);
        map.set_f32(c"DLSSNR.SkinStructureStrength", self.skin);
        map.set_u32(c"DLSSNR.UseAutoMask", u32::from(self.auto_mask));
    }
}

/// The NGX feature and its parameter map. Dropped only behind the lists that name it.
struct Feature {
    handle: usize,
    params: usize,
    /// Our fence's value behind the list that made it.
    made_at: u64,
    /// Nothing was evaluated with it yet.
    fresh: bool,
}

impl Drop for Feature {
    fn drop(&mut self) {
        let Some(ngx) = crate::dlss::ngx() else { return };
        let _held = crate::dlss::lock();
        // SAFETY: both came from NGX, and no list still to run names them.
        unsafe {
            if self.handle != 0 {
                (ngx.release)(self.handle as *mut c_void);
            }
            (ngx.destroy)(self.params as *mut Params);
        }
    }
}

struct Textures {
    proxy: ID3D12Resource,
    model: ID3D12Resource,
    resolved: Arc<HostTexture>,
}

/// What the textures and the feature are made for: made again when any of it changes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Made {
    size: [u32; 2],
    work: [u32; 2],
    picture: Picture,
    preset: u32,
}

struct OwnList {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    sent: u64,
}

struct State {
    fence: ID3D12Fence,
    sent: u64,
    lists: Vec<OwnList>,
    pass: Pass,
    made: Option<(Made, Textures)>,
    feature: Option<Feature>,
    /// Things lists of ours name, each until our fence passes its value.
    retiring: Vec<(u64, Box<dyn Any + Send>)>,
    last_serial: u64,
    scale: Debounced<f32>,
    /// The last present was not evaluated: the model's history is not of the frame before this one.
    gap: bool,
    failures: u32,
    /// The model on a queue of its own ([`ahead`]).
    ahead: Option<ahead::Ahead>,
}

// SAFETY: host objects that are free-threaded, used by whoever holds the lock.
unsafe impl Send for State {}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// The title's picture, let go of the way the host lets go of what its lists name.
struct Held(Option<ID3D12Resource>);

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(texture) = self.0.take() {
            crate::host::retire(texture);
        }
    }
}

fn texture(
    host: &Host,
    [width, height]: [u32; 2],
    format: DXGI_FORMAT,
    state: D3D12_RESOURCE_STATES,
) -> Result<ID3D12Resource, String> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(width),
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: plain creation of a texture.
    unsafe { host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made) }
        .map_err(|e| format!("a {width}x{height} texture of format {} could not be made ({e})", format.0))?;
    let made = made.ok_or("a texture was not made")?;
    crate::hostmem::committed(crate::hostmem::Pool::FrameGen, &heap, &made);
    crate::residency::set_resource(&host.device, &made, crate::residency::Priority::Critical);
    Ok(made)
}

fn slot_available(next: u64, finished: u64) -> bool {
    next.saturating_sub(u64::from(VIEW_RING)) <= finished
}

impl State {
    fn new(host: &Host) -> Result<State, String> {
        // SAFETY: plain object creation.
        let fence = unsafe { host.device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) }
            .map_err(|e| format!("no fence could be made ({e})"))?;
        Ok(State {
            fence,
            sent: 0,
            lists: Vec::new(),
            pass: Pass::new(&host.device)?,
            made: None,
            feature: None,
            retiring: Vec::new(),
            last_serial: 0,
            scale: Debounced::new(scale()),
            gap: true,
            failures: 0,
            ahead: None,
        })
    }

    /// Lets go of what lists that have finished named; our fence's value. None: the device is gone.
    fn reap(&mut self) -> Option<u64> {
        // SAFETY: our fence.
        let finished = unsafe { self.fence.GetCompletedValue() };
        if finished == u64::MAX {
            return None;
        }
        self.retiring.retain(|(value, _)| *value > finished);
        Some(finished)
    }

    fn retire(&mut self, thing: Box<dyn Any + Send>) {
        self.retiring.push((self.sent, thing));
    }

    fn retire_made(&mut self, host: &Host) {
        ahead::settle(host, self);
        ahead::retire_places(self);
        if let Some(feature) = self.feature.take() {
            self.retire(Box::new(feature));
        }
        if let Some((_, textures)) = self.made.take() {
            self.retire(Box::new((textures.proxy, textures.model, textures.resolved)));
        }
        self.gap = true;
    }

    /// Records into a list of ours whose last run has finished and runs it on the graphics queue, behind
    /// everything sent to it and every compute flight in the air. False if it did not run.
    fn run(&mut self, host: &Host, record: impl FnOnce(&ID3D12GraphicsCommandList)) -> bool {
        let Some(finished) = self.reap() else { return false };
        let index = match self.lists.iter().position(|l| l.sent <= finished) {
            Some(i) => i,
            None => {
                // SAFETY: plain object creation.
                let made = unsafe {
                    (|| -> windows::core::Result<OwnList> {
                        let allocator: ID3D12CommandAllocator =
                            host.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                        let list: ID3D12GraphicsCommandList =
                            host.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
                        list.Close()?;
                        Ok(OwnList { allocator, list, sent: 0 })
                    })()
                };
                match made {
                    Ok(list) => {
                        self.lists.push(list);
                        self.lists.len() - 1
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "neural rendering (picture stage): no host list");
                        return false;
                    }
                }
            }
        };
        let own = &mut self.lists[index];
        // SAFETY: the list's last run has finished and `record` records into an open list.
        let recorded = unsafe {
            (|| -> windows::core::Result<()> {
                own.allocator.Reset()?;
                own.list.Reset(&own.allocator, None)?;
                record(&own.list);
                own.list.Close()
            })()
        };
        if let Err(error) = recorded {
            tracing::warn!(%error, "neural rendering (picture stage): a list of ours did not record");
            return false;
        }
        match host.run_own_over_picture(&own.list, &self.fence, self.sent + 1) {
            OwnRun::Submitted => {
                self.sent += 1;
                own.sent = self.sent;
                true
            }
            OwnRun::NotSubmitted(error) => {
                tracing::warn!(%error, "neural rendering (picture stage): a list of ours was not submitted");
                false
            }
            OwnRun::SignalFailed(error) => {
                // It runs, and nothing says when it is done: what it names is never let go.
                let bad = self.lists.swap_remove(index);
                std::mem::forget(bad);
                std::mem::forget(std::mem::take(&mut self.retiring));
                std::mem::forget(self.feature.take());
                std::mem::forget(self.made.take());
                give_up(format!("a submitted list could not be followed ({error})"));
                false
            }
        }
    }
}

fn configure_creation(map: &Map, [width, height]: [u32; 2], tuning: &Tuning) {
    map.set_u32(c"DLSSNR.Enabled", 1);
    map.set_u32(c"Width", width);
    map.set_u32(c"Height", height);
    map.set_u32(c"DLSSNR.Width", width);
    map.set_u32(c"DLSSNR.Height", height);
    map.set_u32(c"CreationNodeMask", 1);
    map.set_u32(c"VisibilityNodeMask", 1);
    map.set_u32(c"DLSSNR.Hint.Render.Preset", tuning.preset);
    map.set_i32(c"FreeMemOnReleaseFeature", 1);
    tuning.set(map);
    map.set_u32(c"DLSSNR.UICorrection", 1);
    for name in [c"DLSSNR.ControlMask", c"DLSSNR.UI", c"DLSSNR.UIAlpha", c"DLSSNR.Backbuffer"] {
        map.set_resource(name, std::ptr::null_mut());
    }
    for name in [
        c"DLSSNR.UISubrectBaseX",
        c"DLSSNR.UISubrectBaseY",
        c"DLSSNR.UISubrectWidth",
        c"DLSSNR.UISubrectHeight",
        c"DLSSNR.UIAlphaSubrectBaseX",
        c"DLSSNR.UIAlphaSubrectBaseY",
        c"DLSSNR.UIAlphaSubrectWidth",
        c"DLSSNR.UIAlphaSubrectHeight",
        c"DLSSNR.BackbufferSubrectBaseX",
        c"DLSSNR.BackbufferSubrectBaseY",
        c"DLSSNR.BackbufferSubrectWidth",
        c"DLSSNR.BackbufferSubrectHeight",
    ] {
        map.set_u32(name, 0);
    }
}

fn set_evaluation(
    map: &Map,
    (color, output): (&ID3D12Resource, &ID3D12Resource),
    inputs: &crate::dlssfg::NeuralInputs,
    size: [u32; 2],
    reset: bool,
    tuning: &Tuning,
) {
    map.set_resource(c"DLSSNR.Color", color.as_raw());
    map.set_resource(c"DLSSNR.Depth", inputs.depth.as_raw());
    map.set_resource(c"DLSSNR.MVec", inputs.vectors.as_raw());
    map.set_resource(c"DLSSNR.Output", output.as_raw());
    map.set_u32(c"DLSSNR.Enabled", 1);
    map.set_u32(c"DLSSNR.Width", size[0]);
    map.set_u32(c"DLSSNR.Height", size[1]);
    map.set_u32(c"DLSSNR.DepthInverted", u32::from(inputs.depth_inverted));
    map.set_u32(c"DLSSNR.Reset", u32::from(reset));
    let extent = |texture: &ID3D12Resource| {
        // SAFETY: a live resource.
        let desc = unsafe { texture.GetDesc() };
        [desc.Width as u32, desc.Height]
    };
    let depth = guide_region(inputs.render, extent(&inputs.depth));
    let vectors = guide_region(inputs.vectors_size, extent(&inputs.vectors));
    for ([base_x, base_y, width, height], region) in [
        (
            [
                c"DLSSNR.ColorSubrectBaseX",
                c"DLSSNR.ColorSubrectBaseY",
                c"DLSSNR.ColorSubrectWidth",
                c"DLSSNR.ColorSubrectHeight",
            ],
            size,
        ),
        (
            [
                c"DLSSNR.OutputSubrectBaseX",
                c"DLSSNR.OutputSubrectBaseY",
                c"DLSSNR.OutputSubrectWidth",
                c"DLSSNR.OutputSubrectHeight",
            ],
            size,
        ),
        (
            [
                c"DLSSNR.DepthSubrectBaseX",
                c"DLSSNR.DepthSubrectBaseY",
                c"DLSSNR.DepthSubrectWidth",
                c"DLSSNR.DepthSubrectHeight",
            ],
            depth,
        ),
        (
            [
                c"DLSSNR.MVecSubrectBaseX",
                c"DLSSNR.MVecSubrectBaseY",
                c"DLSSNR.MVecSubrectWidth",
                c"DLSSNR.MVecSubrectHeight",
            ],
            vectors,
        ),
    ] {
        map.set_u32(base_x, 0);
        map.set_u32(base_y, 0);
        map.set_u32(width, region[0]);
        map.set_u32(height, region[1]);
    }
    map.set_f32(c"DLSSNR.MVecScaleX", scale_or_one(inputs.vectors_scale[0]));
    map.set_f32(c"DLSSNR.MVecScaleY", scale_or_one(inputs.vectors_scale[1]));
    tuning.set(map);
}

/// The picture with the model's change laid on it, or None where the frame is shown as it is. The
/// caller's reads of it go to the graphics queue before the next present writes it again. `beside`: the
/// caller can show the frame from the window's own queue.
#[inline(never)]
pub(crate) fn present(host: &Host, shown: &HostTexture, size: [u32; 2], format: DXGI_FORMAT, beside: bool) -> Option<Enhanced> {
    if !chosen() || GIVEN_UP.get().is_some() {
        return None;
    }
    let _zone = larp_tracy::zone!("neural rendering: present");
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let done = evaluate(host, shown, size, format, beside, &mut guard);
    ACTIVE.store(done.is_some(), Relaxed);
    if GIVEN_UP.get().is_some()
        && let Some(s) = guard.as_mut()
    {
        s.retire_made(host);
    }
    done
}

/// Lays `frame` on `back`, the window's current buffer, in a list on the window's own `queue`, with what
/// `over` records on it in the copy's state. `bare`: the title's colour without its interface, which has the
/// same change laid on it in place; `over` is told whether it has.
pub(crate) fn lay(
    host: &Host,
    queue: &ID3D12CommandQueue,
    frame: &Beside,
    back: &ID3D12Resource,
    bare: Option<&Arc<ID3D12Resource>>,
    over: impl FnOnce(&ID3D12GraphicsCommandList, bool),
) -> crate::overlay::ingame::Sent {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match guard.as_mut() {
        Some(s) => ahead::lay(host, queue, s, frame, back, bare, over),
        None => crate::overlay::ingame::Sent::NotSubmitted,
    }
}

/// For frame generation on a queue of its own ([`crate::dlssfg`]): `frame` as shown, into `into`.
///
/// # Safety
/// `list` is an open direct list that runs on the queue given to [`before_generation`]; `into` is a copy's
/// destination there.
pub(crate) unsafe fn record_for_generation(list: &ID3D12GraphicsCommandList, frame: &Beside, into: &ID3D12Resource) -> bool {
    let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: the caller's.
    guard.as_ref().is_some_and(|s| unsafe { ahead::record(s, list, frame, into) })
}

pub(crate) fn before_generation(queue: &ID3D12CommandQueue, frame: &Beside) -> bool {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_mut().is_some_and(|s| ahead::before(s, queue, frame))
}

pub(crate) fn after_generation(queue: &ID3D12CommandQueue, frame: &Beside) -> bool {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_mut().is_some_and(|s| ahead::after(s, queue, frame))
}

#[inline(never)]
fn evaluate(
    host: &Host,
    shown: &HostTexture,
    size: [u32; 2],
    format: DXGI_FORMAT,
    beside: bool,
    guard: &mut Option<State>,
) -> Option<Enhanced> {
    let ngx = crate::dlss::ngx()?;
    let tuning = Tuning::current()?;
    let inputs = crate::dlssfg::peek_for_neural();
    if guard.is_none() {
        inputs.as_ref()?;
        if crate::nr::ngx_dir().is_none() {
            give_up("nvngx_dlssnr.dll was not found (LARP_DLSS_NR_DIR, bin\\dlssnr)".to_owned());
            return None;
        }
        match State::new(host) {
            Ok(state) => *guard = Some(state),
            Err(why) => {
                give_up(why);
                return None;
            }
        }
    }
    let s = guard.as_mut()?;
    let applied = s.scale.update(scale(), Instant::now());
    let Some(inputs) = inputs.filter(|i| i.serial != s.last_serial) else {
        NO_INPUTS.fetch_add(1, Relaxed);
        ahead::settle(host, s);
        s.gap = true;
        return None;
    };
    s.last_serial = inputs.serial;
    // SAFETY: a live resource.
    let desc = unsafe { shown.texture.GetDesc() };
    let hdr = crate::hdr::hdr_active();
    let known = s.made.as_ref().map(|(m, _)| m.picture);
    let Some(kind) = picture(desc.Format, hdr).filter(|p| valid_surface(&desc, size, format, *p)).filter(|p| {
        known == Some(*p)
            || (usable(&host.device, p.view, false, false)
                && usable(&host.device, p.store, true, false)
                && usable(&host.device, proxy_format(), true, true))
    }) else {
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Relaxed) {
            tracing::info!(
                format = desc.Format.0,
                hdr,
                "neural rendering (picture stage): not applied to a picture of this kind (said once)"
            );
        }
        ahead::settle(host, s);
        s.gap = true;
        return None;
    };
    let made = Made { size, work: work_size(size, applied), picture: kind, preset: tuning.preset };
    let finished = s.reap()?;
    if s.made.as_ref().map(|(m, _)| *m) != Some(made) {
        s.retire_made(host);
        if s.retiring.iter().any(|(value, _)| *value > finished) {
            // The old feature's memory comes back before the new one asks for its own.
            return None;
        }
        s.retiring.clear();
        let textures = (|| {
            Ok::<_, String>(Textures {
                proxy: texture(host, made.work, proxy_format(), PROXY_REST)?,
                model: texture(host, made.work, proxy_format(), OUTPUT_REST)?,
                resolved: Arc::new(HostTexture::own(
                    texture(host, size, kind.store, D3D12_RESOURCE_STATE_COMMON)?,
                    D3D12_RESOURCE_STATE_COMMON.0 as u32,
                )),
            })
        })();
        match textures {
            Ok(textures) => s.made = Some((made, textures)),
            Err(why) => {
                give_up(why);
                return None;
            }
        }
    }
    if s.feature.is_none() {
        make_feature(host, ngx, s, made, &tuning);
        return None;
    }
    let next = s.sent + 1;
    // A list on the window's queue is known to be over two lists of ours later ([`ahead::send`]).
    let views = if ahead::asked() { next + 2 } else { next };
    if !slot_available(views, finished) || s.feature.as_ref().is_some_and(|f| f.made_at > finished) {
        ahead::settle(host, s);
        s.gap = true;
        return None;
    }
    let (handle, params, reset) = s
        .feature
        .as_ref()
        .map(|f| (f.handle, f.params, inputs.reset || f.fresh || s.gap))?;
    let (proxy, model, resolved) =
        s.made.as_ref().map(|(_, t)| (t.proxy.clone(), t.model.clone(), t.resolved.clone()))?;
    let pass = s.pass.clone();
    let work = made.work;
    let constants = Constants {
        mode: 0,
        hdr: u32::from(kind.hdr),
        src_srgb: u32::from(kind.srgb_view),
        same_size: u32::from(work == size),
        src: size,
        work,
        white: model_white(),
        max_ratio: MAX_RATIO,
        mix: tuning.mix.clamp(0.0, 1.0),
        lights: lights(),
        dark: dark(),
    };
    if beside && ahead::asked() {
        return match ahead::send(host, ngx, s, shown, made, inputs, constants, &tuning) {
            Ok(frame) => Some(Enhanced::Beside(frame)),
            Err(why) => {
                give_up(why);
                None
            }
        };
    }
    // The model's history goes on from its last run on the other queue.
    ahead::settle(host, s);
    let next = s.sent + 1;
    let slot = (next % u64::from(VIEW_RING)) as u32 * VIEWS_PER_FRAME;
    let picture_view = Some((&shown.texture, kind.view));
    let mut result = None;
    let ran = s.run(host, |list| {
        let (read, unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_SHADER_RESOURCE);
        // SAFETY: an open list of ours; the title's picture, bracketed to where a shader reads it; our
        // textures, at rest before and after; a live feature and map, under NGX's lock.
        unsafe {
            crate::barriers::record_textures(list, &read);
            list.ResourceBarrier(&[transition(&proxy, PROXY_REST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
            pass.dispatch(list, slot, [picture_view, None, None], (&proxy, proxy_format()), &constants, work);
            list.ResourceBarrier(&[transition(&proxy, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, PROXY_REST)]);
            let map = Map { params: params as *mut Params, layout: ngx.layout };
            let evaluated = {
                let _held = crate::dlss::lock();
                set_evaluation(&map, (&proxy, &model), &inputs, work, reset, &tuning);
                (ngx.evaluate)(list.as_raw(), handle as *const c_void, map.params, std::ptr::null())
            };
            result = Some(evaluated);
            if succeeded(evaluated) {
                let read_back = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
                list.ResourceBarrier(&[
                    transition(&model, OUTPUT_REST, read_back),
                    transition(&resolved.texture, D3D12_RESOURCE_STATE_COMMON, OUTPUT_REST),
                ]);
                pass.dispatch(
                    list,
                    slot + 4,
                    [picture_view, Some((&proxy, proxy_format())), Some((&model, proxy_format()))],
                    (&resolved.texture, kind.store),
                    &Constants { mode: 1, ..constants },
                    size,
                );
                list.ResourceBarrier(&[
                    transition(&model, read_back, OUTPUT_REST),
                    transition(&resolved.texture, OUTPUT_REST, D3D12_RESOURCE_STATE_COMMON),
                ]);
            }
            crate::barriers::record_textures(list, &unread);
        }
    });
    let good = ran && result.is_some_and(succeeded);
    if good {
        s.failures = 0;
        s.gap = false;
        if let Some(f) = s.feature.as_mut() {
            f.fresh = false;
        }
        if EVALUATED.fetch_add(1, Relaxed) == 0 {
            tracing::info!(
                picture = format_args!("{}x{} format {}", size[0], size[1], format.0),
                model = format_args!("{}x{}", work[0], work[1]),
                hdr10 = kind.hdr,
                ?tuning,
                "neural rendering (picture stage): the first frame was evaluated"
            );
        }
    } else {
        s.failures += 1;
        s.gap = true;
        if s.failures >= GIVE_UP_AFTER {
            give_up(match result {
                Some(code) => format!("NGX refused {GIVE_UP_AFTER} evaluations in a row (last {})", crate::dlss::result_text(code)),
                None => format!("{GIVE_UP_AFTER} lists in a row did not run"),
            });
        }
    }
    // Until that list has run: the guides, our textures and the picture it reads.
    s.retire(Box::new((
        inputs.hold,
        inputs.depth,
        inputs.vectors,
        proxy,
        model,
        resolved.clone(),
        Held(Some(shown.texture.clone())),
    )));
    good.then_some(Enhanced::Picture(resolved))
}

#[inline(never)]
fn make_feature(host: &Host, ngx: &crate::dlss::Ngx, s: &mut State, made: Made, tuning: &Tuning) {
    if let Some(why) = crate::nr::refusal(ngx) {
        return give_up(why);
    }
    host.log_video_memory("right before the neural rendering feature is made");
    let mut params = std::ptr::null_mut();
    let result = {
        let _held = crate::dlss::lock();
        // SAFETY: NGX writes the map it allocates, under its lock.
        unsafe { (ngx.allocate)(&mut params) }
    };
    if !succeeded(result) || params.is_null() {
        return give_up(format!("NGX gave no parameter map ({})", crate::dlss::result_text(result)));
    }
    let mut feature = Feature { handle: 0, params: params as usize, made_at: 0, fresh: true };
    let mut created = 0;
    let ran = s.run(host, |list| {
        let _held = crate::dlss::lock();
        let map = Map { params, layout: ngx.layout };
        configure_creation(&map, made.work, tuning);
        let mut handle = std::ptr::null_mut();
        // SAFETY: an open list of ours, a live map and out pointer, under NGX's lock.
        created = unsafe {
            (ngx.create)(list.as_raw(), crate::nr::NEURAL_RENDERING as i32, params, &mut handle)
        };
        feature.handle = handle as usize;
    });
    feature.made_at = s.sent;
    if !ran || !succeeded(created) || feature.handle == 0 {
        s.retire(Box::new(feature));
        return give_up(if ran {
            format!("NGX refused the feature ({})", crate::dlss::result_text(created))
        } else {
            "the list that makes the feature did not run".to_owned()
        });
    }
    s.feature = Some(feature);
    s.gap = true;
    host.log_video_memory("right after the neural rendering feature is made");
    tracing::info!(
        picture = format_args!("{}x{}", made.size[0], made.size[1]),
        model = format_args!("{}x{}", made.work[0], made.work[1]),
        hdr10 = made.picture.hdr,
        ?tuning,
        "neural rendering (picture stage): feature made"
    );
}

/// The nits the model is told are white: the start's, so that a slider moved in play changes neither
/// the model's exposure nor its history.
fn model_white() -> f32 {
    static WHITE: OnceLock<f32> = OnceLock::new();
    *WHITE.get_or_init(crate::hdr::paper_white)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stage_and_the_scale_are_read_from_their_variables() {
        assert!(stage_is_picture(None) && stage_is_picture(Some("picture")) && stage_is_picture(Some("")));
        assert!(!stage_is_picture(Some(" Upscaler ")));
        for (text, scale) in [("75", 0.75), ("75%", 0.75), ("0.75", 0.75), ("100", 1.0), ("1", 1.0), ("40", 0.5), ("5", 0.25)] {
            assert_eq!(parse_scale(Some(text)), scale, "{text}");
        }
        for text in [None, Some(""), Some("x"), Some("nan"), Some("-50"), Some("0")] {
            assert_eq!(parse_scale(text), DEFAULT_SCALE, "{text:?}");
        }
    }

    #[test]
    fn the_working_size_is_even_and_never_under_64() {
        assert_eq!(work_size([3840, 2160], 1.0), [3840, 2160]);
        assert_eq!(work_size([3840, 2160], 0.75), [2880, 1620]);
        assert_eq!(work_size([100, 40], 0.25), [64, 40]);
    }

    #[test]
    fn only_hdr10_pictures_are_taken_in_hdr() {
        assert!(picture(DXGI_FORMAT(24), true).is_some_and(|p| p.hdr));
        assert!(picture(DXGI_FORMAT(28), true).is_none());
        assert!(picture(DXGI_FORMAT(29), false).is_some_and(|p| p.srgb_view && p.store.0 == 28));
        assert!(picture(DXGI_FORMAT(10), false).is_none());
    }

    #[test]
    fn a_choice_is_applied_once_it_stands_still() {
        let start = Instant::now();
        let mut d = Debounced::new(1.0f32);
        assert_eq!(d.update(0.5, start), 1.0);
        assert_eq!(d.update(0.75, start + Duration::from_millis(200)), 1.0);
        assert_eq!(d.update(0.75, start + Duration::from_millis(300)), 1.0);
        assert_eq!(d.update(0.75, start + Duration::from_millis(460)), 0.75);
    }

    #[test]
    fn the_shader_compiles() {
        crate::host::compile(SHADER, windows::core::s!("main"), windows::core::s!("cs_5_1")).unwrap();
    }

    #[test]
    fn the_part_of_a_light_kept_is_read_from_the_variable() {
        for value in [None, Some(""), Some("x"), Some("nan")] {
            assert_eq!(lights_kept(value), LIGHTS_KEPT, "{value:?}");
        }
        for (value, kept) in [("0", 0.0), ("off", 0.0), ("0.5", 0.5), ("7", 1.0), ("-1", 0.0)] {
            assert_eq!(lights_kept(Some(value)), kept, "{value}");
        }
    }
}
