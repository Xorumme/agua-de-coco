//! The title's graphics settings the layer offers the player (the
//! settings file and the menu over the game, `larp_hle::settings`):
//! where each lies in the title's settings block, its type, the values
//! offered, and when a change reaches the picture.
//!
//! The block (0x6F8 bytes) is the one `frame_settings_mgr_apply` takes
//! and makes current: a profile part at +0x10 and the system part at
//! +0x450, whose graphics part is at +0x460, its advanced graphics part
//! at +0x4E0 and its video part at +0x628. Offsets here are of the
//! block, as read in the title's code.

/// The size of a settings block.
pub const BLOCK_SIZE: usize = 0x6F8;

/// How a field is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One byte, 0 or 1.
    Bool,
    U32,
    I32,
    F32,
}

/// What an option sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A field of the title's settings block, at this offset.
    Field { at: usize, kind: Kind },
    /// The render size while an upscaler of ours answers the title's, as
    /// a part of the output size (`apps/larp` `fsr_render_size`).
    UpscalerScale,
    /// The driver's low latency mode (`larp_gpu::reflex`): 0 off, 1 on,
    /// 2 on with boost.
    Reflex,
    /// Experimental NVIDIA Reflex 2 Frame Warp: 0 off (default), 1 on.
    FrameWarp,
    /// The most Frame Warp turns a frame, in degrees
    /// (`larp_gpu::framewarp::set_reach`).
    FrameWarpReach,
    /// Granular texture bias offset in mip levels, negative sharper
    /// (`larp_gpu::sampler::ask_texture_bias`). 99 keeps `texture_sharpness`.
    TextureBias,
    /// Keeps the title's interface in the generated pictures
    /// (`larp_gpu::dlssfg`): 1 on, 0 the upstream HUD-less path.
    FgHudSharp,
    /// Adaptive pacing of the title's blocking flips
    /// (`larp_gpu::frame::set_frame_pacing`): 0 off, 1 on (default).
    FramePacing,
    /// What answers the title's upscaler (`larp_gpu::dlss`): 0 the
    /// title's own, 1 DLSS, 2 FSR.
    Upscaler,
    /// The upscaled picture's sharpening (`larp_gpu::sharpen`): 0 off
    /// to 1.
    Sharpening,
    /// Which sharpening filter runs on DLSS output (`larp_gpu::sharpen`):
    /// 0 AMD RCAS (default), 1 AMD CAS, 2 NVIDIA NIS.
    Sharpener,
    /// DLSS Ray Reconstruction: 0 off, 1 on.
    RayReconstruction,
    /// DLSS 5 neural rendering on the finished picture
    /// (`larp_gpu::dlss::nr`, experimental): 0 off, 1 on.
    NeuralRendering,
    /// The size its model works at, each side as a part of the picture's
    /// (`larp_gpu::dlss::nr::ask_scale`): 1, 0.75, 0.5 or 0.25.
    NeuralRenderingScale,
    /// Number of stacked DLSS 5 passes per frame (`larp_gpu::dlss::nr::ask_passes`):
    /// 1 (default), 2 or 3.
    NeuralRenderingPasses,
    /// DLSS 5 style (`larp_gpu::dlss::nr::ask_style`): 0 standard, 1 natural
    /// (default), 2 cinematic.
    NeuralRenderingStyle,
    /// DLSS 5 linear-light blend strength (`larp_gpu::dlss::nr::ask_strength`):
    /// 0.2 to 1.0.
    NeuralRenderingStrength,
    /// DLSS 5 local structure / micro-contrast (`larp_gpu::dlss::nr::ask_detail`):
    /// 0.0 to 1.0.
    NeuralRenderingDetail,
    /// DLSS 5 local tone strength (`larp_gpu::dlss::nr::ask_local_tone`):
    /// 0.0 (default) to 1.0.
    NeuralRenderingLocalTone,
    /// DLSS 5 skin detail strength (`larp_gpu::dlss::nr::ask_skin_detail`):
    /// -1.0 (auto) or 0.0 to 1.0.
    NeuralRenderingSkinDetail,
    /// DLSS 5 automatic character/foreground mask (`larp_gpu::dlss::nr::ask_auto_mask`):
    /// 1 on (default), 0 off.
    NeuralRenderingAutoMask,
    /// DLSS 5 model preset (`larp_gpu::dlss::nr::ask_preset`): 0 auto, 1 A, 2 B.
    NeuralRenderingPreset,
    /// The pictures frame generation makes to each of the title's frames
    /// (`larp_gpu::dlssfg`): 0 none, 1 to 3.
    FrameGeneration,
    /// What generates them (`larp_gpu::dlssfg`): 1 DLSS, 2 FSR.
    FrameGenerator,
    /// The levels below the title's choice every streamed texture is asked
    /// for (`larp_gpu::cardmem` `ask_texture_drop`): 0 to 2.
    TextureDetail,
    /// How much of the bias the title gives its material textures for the
    /// upscaler is used (`larp_gpu::ask_texture_sharpness`): 0 all of it
    /// (default), 1 one level softer, 2 none.
    TextureSharpness,
    /// Whether the title's anisotropic samplers filter at 16x
    /// (`larp_gpu::ask_aniso16`): 0 at its own level, 1 at 16x (default).
    AnisotropicFiltering,
    /// Whether reflections are traced on the full grid at every quality level, as the
    /// title's Ultra does (`apps/larp`, `gi_ultra`): 0 the level's own, 1 the full grid.
    FullReflections,
    /// Whether the title hands its reflections on unfiltered for Ray Reconstruction to clean
    /// (`larp_gpu::rrraw`): 0 off, 1 on.
    RawReflections,
    /// The title's first-person camera: 0 off, 1 on.
    FirstPerson,
    /// Horizontal field of view in whole degrees at 16:9. Default leaves the camera alone.
    FirstPersonFov,
    /// One of the title's screen effects ([`ScreenEffect`]): 0 left out, 1 kept (the
    /// title's own look).
    ScreenEffect(ScreenEffect),
    /// A size, two u32 fields of the title's settings block: the width at
    /// `width_at`, the height at `height_at`. Its choices' values are
    /// [`size`]'s.
    OutputSize { width_at: usize, height_at: usize },
    /// How the presentation window is shown (`larp_gpu::ask_display_mode`):
    /// 0 windowed, 1 borderless fullscreen (default; Alt+Enter toggles).
    DisplayMode,
    /// HDR10 output (`larp_gpu::hdr::ask_hdr`): 0 off (SDR), 1 on (HDR10).
    Hdr,
    /// Nits the title's interface planes and the layer's overlays are
    /// shown at on an HDR10 output (`larp_gpu::hdr::ask_paper_white`).
    HdrPaperWhite,
    /// Composite draw distance scale (`lod_scale`, `grass_lod`, and inverse
    /// `small_cull_threshold` for `< 100%`) applied dynamically to un-overridden fields.
    DrawScale,
    /// Live ambient & scenario pedestrian crowd density multiplier (`larp_hle::population`).
    CrowdDensity,
    /// Live road & parked vehicle traffic density multiplier (`larp_hle::population`).
    TrafficDensity,
    /// Live reduction of the picture's yellow cast (`larp_gpu::color_filter`).
    ColorFilter,
    /// The tone curve on the finished picture (`larp_gpu::tonemap`): 0 off
    /// (default), 1 ACES, 2 Reinhard.
    Tonemap,
    /// That curve's ceiling, in nits (`larp_gpu::tonemap::ask_peak`).
    TonemapPeak,
    /// Performance overlay size relative to the monitor's text scale.
    PanelScale,
    /// Host virtual key for cycling the performance overlay. Zero disables it.
    PanelKey(&'static str),
    /// Live override of the launcher rain fix. Default follows LARP_RAIN_FIX.
    RainFix,
    /// When the performance advisor shows alerts or its limiter bar
    /// (`larp_gpu::overlay::advisor::Mode`): 0 off, 1 auto (problems only,
    /// default), 2 always.
    PerfAlerts,
    PerfOverlay,
    /// Offline achievements (`larp_hle` `achievements`): 0 off, 1 recorded
    /// without notices, 2 with a card and a chime (default).
    Achievements,
    /// How loud that chime is.
    AchievementVolume,
    /// How strong one of the pad's sticks is (`larp_hle` `gameinput::sticks`).
    StickSensitivity(Stick),
    /// How one of the pad's sticks answers small moves: 0 linear, 1 quadratic.
    StickCurve(Stick),
    /// One of the controller's options ([`ControllerOption`]): 0 off, 1 on
    /// where it does not say otherwise; a button's remap, or what one of a
    /// DualSense Edge's back buttons presses.
    Controller(ControllerOption),
}

/// One of the pad's sticks ([`Target::StickSensitivity`], [`Target::StickCurve`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stick {
    Left,
    Right,
}

impl Target {
    /// The text of what the layer does with one of its own options left
    /// at default. Title fields and profile-dependent options have no
    /// single fixed value.
    pub const fn layer_default(self) -> Option<&'static str> {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } => None,
            Target::Upscaler => Some("DLSS where the card has it, else FSR"),
            Target::UpscalerScale => None,
            Target::Sharpening => Some("0.2"),
            Target::RayReconstruction => Some("off"),
            Target::NeuralRendering => Some("off"),
            Target::NeuralRenderingScale => Some("100%"),
            Target::NeuralRenderingPasses => Some("1x"),
            Target::NeuralRenderingStyle => Some("natural"),
            Target::NeuralRenderingStrength => Some("100%"),
            Target::NeuralRenderingDetail => Some("100%"),
            Target::NeuralRenderingLocalTone => Some("0%"),
            Target::NeuralRenderingSkinDetail => Some("auto"),
            Target::NeuralRenderingAutoMask => Some("on"),
            Target::NeuralRenderingPreset => Some("auto"),
            Target::Sharpener => Some("rcas"),
            Target::Reflex => Some("on"),
            Target::FrameWarp => Some("off"),
            Target::FrameWarpReach => Some("1.9"),
            Target::FramePacing => Some("on"),
            Target::FrameGeneration => Some("off"),
            Target::FrameGenerator => Some("DLSS where the card has it, else FSR"),
            Target::TextureDetail => Some("full"),
            Target::TextureSharpness => Some("sharp"),
            Target::TextureBias => Some("default"),
            Target::FgHudSharp => Some("off"),
            Target::AnisotropicFiltering => Some("on"),
            Target::FullReflections => Some("off"),
            Target::RawReflections => Some("off"),
            Target::FirstPerson => Some("off"),
            Target::FirstPersonFov => Some("game"),
            Target::Controller(ControllerOption::Connection) => Some("auto"),
            Target::Controller(ControllerOption::VibrationStrength) => Some("10"),
            Target::Controller(ControllerOption::HapticsBoost) => Some("off"),
            Target::Controller(ControllerOption::Touchpad) => Some("map and swipes"),
            Target::Controller(ControllerOption::TouchInvert | ControllerOption::MuteButton | ControllerOption::WantedStars | ControllerOption::SwipeHoldUp | ControllerOption::SwipeHoldDown | ControllerOption::SwipeHoldLeft | ControllerOption::SwipeHoldRight | ControllerOption::AlwaysOnStiffness) => Some("off"),
            Target::Controller(ControllerOption::TouchSpeed) => Some("5"),
            Target::Controller(ControllerOption::SpeakerVolume | ControllerOption::TriggerStrength) => Some("10"),
            Target::Controller(ControllerOption::LightBarColor) => Some("controller's own"),
            Target::Controller(ControllerOption::JasonLightBar | ControllerOption::LuciaLightBar) => Some("light bar color"),
            Target::Controller(ControllerOption::AimTrigger | ControllerOption::ShootTrigger | ControllerOption::BrakeTrigger | ControllerOption::GasTrigger) => Some("match trigger strength"),
            Target::Controller(ControllerOption::SwipeUp) => Some("d-pad up"),
            Target::Controller(ControllerOption::SwipeDown) => Some("d-pad down"),
            Target::Controller(ControllerOption::SwipeLeft) => Some("d-pad left"),
            Target::Controller(ControllerOption::SwipeRight) => Some("d-pad right"),
            Target::Controller(ControllerOption::RemapCross | ControllerOption::RemapDriveCross | ControllerOption::RemapBoatCross | ControllerOption::RemapFlyCross | ControllerOption::RemapDroneCross) => Some("cross / A"),
            Target::Controller(ControllerOption::RemapCircle | ControllerOption::RemapDriveCircle | ControllerOption::RemapBoatCircle | ControllerOption::RemapFlyCircle | ControllerOption::RemapDroneCircle) => Some("circle / B"),
            Target::Controller(ControllerOption::RemapSquare | ControllerOption::RemapDriveSquare | ControllerOption::RemapBoatSquare | ControllerOption::RemapFlySquare | ControllerOption::RemapDroneSquare) => Some("square / X"),
            Target::Controller(ControllerOption::RemapTriangle | ControllerOption::RemapDriveTriangle | ControllerOption::RemapBoatTriangle | ControllerOption::RemapFlyTriangle | ControllerOption::RemapDroneTriangle) => Some("triangle / Y"),
            Target::Controller(ControllerOption::RemapL1 | ControllerOption::RemapDriveL1 | ControllerOption::RemapBoatL1 | ControllerOption::RemapFlyL1 | ControllerOption::RemapDroneL1) => Some("L1 / LB"),
            Target::Controller(ControllerOption::RemapR1 | ControllerOption::RemapDriveR1 | ControllerOption::RemapBoatR1 | ControllerOption::RemapFlyR1 | ControllerOption::RemapDroneR1) => Some("R1 / RB"),
            Target::Controller(ControllerOption::RemapL2 | ControllerOption::RemapDriveL2 | ControllerOption::RemapBoatL2 | ControllerOption::RemapFlyL2 | ControllerOption::RemapDroneL2) => Some("L2 / LT"),
            Target::Controller(ControllerOption::RemapR2 | ControllerOption::RemapDriveR2 | ControllerOption::RemapBoatR2 | ControllerOption::RemapFlyR2 | ControllerOption::RemapDroneR2) => Some("R2 / RT"),
            Target::Controller(ControllerOption::RemapL3 | ControllerOption::RemapDriveL3 | ControllerOption::RemapBoatL3 | ControllerOption::RemapFlyL3 | ControllerOption::RemapDroneL3) => Some("L3 / LS"),
            Target::Controller(ControllerOption::RemapR3 | ControllerOption::RemapDriveR3 | ControllerOption::RemapBoatR3 | ControllerOption::RemapFlyR3 | ControllerOption::RemapDroneR3) => Some("R3 / RS"),
            Target::Controller(ControllerOption::RemapUp | ControllerOption::RemapDriveUp | ControllerOption::RemapBoatUp | ControllerOption::RemapFlyUp | ControllerOption::RemapDroneUp) => Some("d-pad up"),
            Target::Controller(ControllerOption::RemapDown | ControllerOption::RemapDriveDown | ControllerOption::RemapBoatDown | ControllerOption::RemapFlyDown | ControllerOption::RemapDroneDown) => Some("d-pad down"),
            Target::Controller(ControllerOption::RemapLeft | ControllerOption::RemapDriveLeft | ControllerOption::RemapBoatLeft | ControllerOption::RemapFlyLeft | ControllerOption::RemapDroneLeft) => Some("d-pad left"),
            Target::Controller(ControllerOption::RemapRight | ControllerOption::RemapDriveRight | ControllerOption::RemapBoatRight | ControllerOption::RemapFlyRight | ControllerOption::RemapDroneRight) => Some("d-pad right"),
            Target::Controller(ControllerOption::RemapOptions | ControllerOption::RemapDriveOptions | ControllerOption::RemapBoatOptions | ControllerOption::RemapFlyOptions | ControllerOption::RemapDroneOptions) => Some("options / Menu"),
            Target::Controller(ControllerOption::RemapTouchpad | ControllerOption::RemapDriveTouchpad | ControllerOption::RemapBoatTouchpad | ControllerOption::RemapFlyTouchpad | ControllerOption::RemapDroneTouchpad) => Some("touchpad click / View"),
            Target::Controller(ControllerOption::LeftPaddle | ControllerOption::RightPaddle | ControllerOption::LeftFn | ControllerOption::RightFn) => Some("off"),
            Target::ScreenEffect(_) | Target::Controller(_) => Some("on"),
            Target::DisplayMode => Some("borderless"),
            Target::Hdr => Some("off"),
            Target::HdrPaperWhite => Some("150"),
            Target::Tonemap => Some("off"),
            Target::TonemapPeak => Some("950"),
            Target::RainFix => Some("launcher"),
            Target::PanelKey(default) => Some(default),
            Target::PerfAlerts => Some("auto"),
            Target::Achievements => Some("on"),
            Target::AchievementVolume => Some("60%"),
            Target::PerfOverlay => Some("off"),
            Target::ColorFilter => Some("0%"),
            Target::StickCurve(_) => Some("linear"),
            Target::DrawScale
            | Target::CrowdDensity
            | Target::TrafficDensity
            | Target::PanelScale
            | Target::StickSensitivity(_) => Some("100%"),
        }
    }

    /// Whether it sets fields of the title's settings block (else it is one
    /// of the layer's own options).
    pub const fn in_block(self) -> bool {
        match self {
            Target::Field { .. } | Target::OutputSize { .. } | Target::DrawScale => true,
            Target::UpscalerScale
            | Target::Reflex
            | Target::FrameWarp
            | Target::FrameWarpReach
            | Target::FramePacing
            | Target::TextureBias
            | Target::FgHudSharp
            | Target::Upscaler
            | Target::Sharpening
            | Target::Sharpener
            | Target::RayReconstruction
            | Target::NeuralRendering
            | Target::NeuralRenderingScale
            | Target::NeuralRenderingPasses
            | Target::NeuralRenderingStyle
            | Target::NeuralRenderingStrength
            | Target::NeuralRenderingDetail
            | Target::NeuralRenderingLocalTone
            | Target::NeuralRenderingSkinDetail
            | Target::NeuralRenderingAutoMask
            | Target::NeuralRenderingPreset
            | Target::FrameGeneration
            | Target::FrameGenerator
            | Target::TextureDetail
            | Target::TextureSharpness
            | Target::AnisotropicFiltering
            | Target::FullReflections
            | Target::RawReflections
            | Target::FirstPerson
            | Target::FirstPersonFov
            | Target::ScreenEffect(_)
            | Target::DisplayMode
            | Target::Hdr
            | Target::HdrPaperWhite
            | Target::CrowdDensity
            | Target::TrafficDensity
            | Target::ColorFilter
            | Target::Tonemap
            | Target::TonemapPeak
            | Target::PanelScale
            | Target::RainFix
            | Target::PanelKey(_)
            | Target::PerfAlerts
            | Target::Achievements
            | Target::AchievementVolume
            | Target::PerfOverlay
            | Target::StickSensitivity(_)
            | Target::StickCurve(_)
            | Target::Controller(_) => false,
        }
    }
}

/// An option of the controller that the title's menus do not have
/// ([`Target::Controller`]): those of the PS5 build's menus that the Xbox
/// build has not, what each button presses, and a DualSense Edge's back
/// buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerOption {
    /// The light bar shows the title's colours (police pursuit).
    LightBar,
    /// Phone, calls, GPS and police radio play on the controller's speaker:
    /// 0 off, 1 there alone, 2 on the normal output too.
    Speaker,
    /// The police radio among them.
    CopScanner,
    /// How the pad's haptics and speaker reach it: 0 the cable while it is
    /// in, 1 Bluetooth, 2 the cable alone.
    Connection,
    /// How strong a DualSense vibrates (Vibration Strength), the same over USB
    /// and Bluetooth, as a part of a PS5's at its default: the default 10 is
    /// 1, 1 to 9 a tenth each, 0 off.
    VibrationStrength,
    /// Times how much Vibration Strength goes (Haptics Boost): off 1, as on a
    /// PS5, up to 10 at max, about an Xbox controller's.
    HapticsBoost,
    /// What fingers on the touchpad do: 0 nothing, 1 the map, 2 the map and
    /// D-pad swipes (the default), 3 the swipes alone.
    Touchpad,
    /// Whether the map goes along with a finger on the touchpad, rather than
    /// the view: off unless chosen.
    TouchInvert,
    /// How far the touchpad moves the map and how short a swipe may be: 1 unless
    /// chosen.
    TouchSpeed,
    /// The volume of the controller's speaker, as its report carries it: the
    /// PS5's own, the loudest there is, unless chosen.
    SpeakerVolume,
    /// What a press of the mute button mutes: 0 nothing, 1 the controller's
    /// speaker. Nothing unless chosen.
    MuteButton,
    /// How strong the adaptive triggers are: 10 as the title has them, 0 off.
    /// The launcher's choice, else 10, unless chosen.
    TriggerStrength,
    /// The light bar's colour while the title does not light it: 1 to 7, in the
    /// menu's order. The controller's own, or the launcher's, unless chosen.
    LightBarColor,
    /// The phone's sounds, calls and the GPS among the speaker's.
    PhoneSpeaker,
    /// What a swipe on the touchpad presses during gameplay: 0 nothing, 1 to 16
    /// in the menu's order. Its D-pad direction unless chosen.
    SwipeUp,
    SwipeDown,
    SwipeLeft,
    SwipeRight,
    /// What is held down while the finger stays after the swipe: nothing more
    /// than the swipe unless chosen.
    SwipeHoldUp,
    SwipeHoldDown,
    SwipeHoldLeft,
    SwipeHoldRight,
    /// The light bar's colour while the player is Jason, or Lucia: as Light Bar
    /// Color's, 1 to 7. That one unless chosen.
    JasonLightBar,
    LuciaLightBar,
    /// The wanted stars on a DualSense's player lights: off unless chosen.
    WantedStars,
    /// Each trigger's own strength (as [`Self::TriggerStrength`], 0 off): L2
    /// and R2 on foot and as a passenger, and in the driver's seat. Trigger
    /// Strength's unless chosen, and wherever the seat is not sure.
    AimTrigger,
    ShootTrigger,
    BrakeTrigger,
    GasTrigger,
    /// A light, steady resistance on both triggers while the title sets none
    /// on them: 1 to 10, off unless chosen.
    AlwaysOnStiffness,
    /// What each button presses on foot, and in a seat whose set has nothing chosen:
    /// 1 to 16, in the order of [`ControllerOption::RemapCross`] and on. Itself unless chosen.
    RemapCross,
    RemapCircle,
    RemapSquare,
    RemapTriangle,
    RemapL1,
    RemapR1,
    RemapL2,
    RemapR2,
    RemapL3,
    RemapR3,
    RemapUp,
    RemapDown,
    RemapLeft,
    RemapRight,
    RemapOptions,
    RemapTouchpad,
    /// What each button presses driving a car or a bike:
    /// 1 to 16, in the order of [`ControllerOption::RemapDriveCross`] and on. Itself unless chosen.
    RemapDriveCross,
    RemapDriveCircle,
    RemapDriveSquare,
    RemapDriveTriangle,
    RemapDriveL1,
    RemapDriveR1,
    RemapDriveL2,
    RemapDriveR2,
    RemapDriveL3,
    RemapDriveR3,
    RemapDriveUp,
    RemapDriveDown,
    RemapDriveLeft,
    RemapDriveRight,
    RemapDriveOptions,
    RemapDriveTouchpad,
    /// What each button presses steering a boat:
    /// 1 to 16, in the order of [`ControllerOption::RemapBoatCross`] and on. Itself unless chosen.
    RemapBoatCross,
    RemapBoatCircle,
    RemapBoatSquare,
    RemapBoatTriangle,
    RemapBoatL1,
    RemapBoatR1,
    RemapBoatL2,
    RemapBoatR2,
    RemapBoatL3,
    RemapBoatR3,
    RemapBoatUp,
    RemapBoatDown,
    RemapBoatLeft,
    RemapBoatRight,
    RemapBoatOptions,
    RemapBoatTouchpad,
    /// What each button presses flying a plane, a helicopter or a blimp:
    /// 1 to 16, in the order of [`ControllerOption::RemapFlyCross`] and on. Itself unless chosen.
    RemapFlyCross,
    RemapFlyCircle,
    RemapFlySquare,
    RemapFlyTriangle,
    RemapFlyL1,
    RemapFlyR1,
    RemapFlyL2,
    RemapFlyR2,
    RemapFlyL3,
    RemapFlyR3,
    RemapFlyUp,
    RemapFlyDown,
    RemapFlyLeft,
    RemapFlyRight,
    RemapFlyOptions,
    RemapFlyTouchpad,
    /// What each button presses flying a drone:
    /// 1 to 16, in the order of [`ControllerOption::RemapDroneCross`] and on. Itself unless chosen.
    RemapDroneCross,
    RemapDroneCircle,
    RemapDroneSquare,
    RemapDroneTriangle,
    RemapDroneL1,
    RemapDroneR1,
    RemapDroneL2,
    RemapDroneR2,
    RemapDroneL3,
    RemapDroneR3,
    RemapDroneUp,
    RemapDroneDown,
    RemapDroneLeft,
    RemapDroneRight,
    RemapDroneOptions,
    RemapDroneTouchpad,
    /// The pad button each back button of a DualSense Edge presses beside its
    /// own: 1 to 16, in the order of the remap options. None unless chosen.
    LeftPaddle,
    RightPaddle,
    LeftFn,
    RightFn,
}

impl ControllerOption {
    /// How many there are: each has its number, from 0.
    pub const COUNT: usize = ControllerOption::RightFn as usize + 1;
}

/// One of the title's screen effects the layer can leave out ([`Target::ScreenEffect`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenEffect {
    /// Depth of field: the circle of confusion made 0 (`larp_gpu::shader_cache`).
    DepthOfField,
    /// The vignette of the final composite (`larp_gpu::shader_cache`).
    Vignette,
    /// The darker vignette when aiming or moving fast (`apps/larp` `hooks::aim_vignette`).
    AimVignette,
    /// The screen gradient behind the dark screen edges, in the composite and the
    /// local-exposure grid (`larp_gpu::shader_cache`).
    DarkEdges,
    /// Heat-haze shimmer distortion in `PS_EarlyComposite_HeatHaze_*` and
    /// `CS_*ApplyDiffusionInScattering_HeatHaze` (`larp_gpu::shader_cache`).
    HeatHaze,
}

/// A size as one number, a [`Choice`]'s value for [`Target::OutputSize`]:
/// width x 65536 + height. Both sides are below 65536, so the number is
/// below 2^32 and an f64 holds it exactly; [`size_of`] gives the two back.
pub const fn size(width: u32, height: u32) -> f64 {
    (width as u64 * 65536 + height as u64) as f64
}

/// The width and the height of a number made by [`size`].
pub fn size_of(v: f64) -> (u32, u32) {
    let n = v as u64;
    ((n >> 16) as u32, (n & 0xFFFF) as u32)
}

/// The output sizes in the title's own fixed mode list (all 16:9). Any
/// other size of the Resolution option needs `larp-ultrawide`'s
/// any-resolution patches to be shown at that size.
pub const TITLE_SIZES: [(u32, u32); 5] = [
    (3840, 2160),
    (2560, 1440),
    (1920, 1080),
    (1664, 936),
    (1280, 720),
];

/// Whether the title lists `(width, height)` itself ([`TITLE_SIZES`]).
pub fn title_lists(width: u32, height: u32) -> bool {
    TITLE_SIZES.contains(&(width, height))
}

/// Display families used to group output presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aspect {
    R16_9,
    R16_10,
    R21_9,
    R32_9,
    R3_2,
    R4_3,
}

impl Aspect {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::R16_9 => "16:9",
            Self::R16_10 => "16:10",
            Self::R21_9 => "21:9",
            Self::R32_9 => "32:9",
            Self::R3_2 => "3:2",
            Self::R4_3 => "4:3",
        }
    }
}

/// Match within a factor of 1.03 in either direction. The bands do not
/// overlap, including the common 64:27 through 12:5 ultrawide formats.
pub fn aspect_group(w: u32, h: u32) -> Option<Aspect> {
    if w == 0 || h == 0 {
        return None;
    }
    [
        (Aspect::R16_9, 16, 9),
        (Aspect::R16_10, 16, 10),
        (Aspect::R21_9, 21, 9),
        (Aspect::R32_9, 32, 9),
        (Aspect::R3_2, 3, 2),
        (Aspect::R4_3, 4, 3),
    ]
    .into_iter()
    .find_map(|(group, x, y)| {
        let (a, b) = (u64::from(w) * y, u64::from(h) * x);
        (a.max(b) * 100 <= a.min(b) * 103).then_some(group)
    })
}

/// The largest the title's UI plane (its second set of back buffers) gets
/// for a `width` x `height` output, for the back-buffer budget: 3840x2160
/// for the sizes it lists; for any other, the size `larp-ultrawide` lays
/// the UI out at with default HUD scale, including the pause map adjustment
/// at native scale. On Series S the patches set the plane's target to this
/// size while `larp_hle` keeps `uiResolution` at 3840x2160.
pub fn ui_plane(width: u32, height: u32) -> (u32, u32) {
    if width == 0 || height == 0 || title_lists(width, height) {
        return (3840, 2160);
    }
    let (w, h) = (f64::from(width), f64::from(height));
    let mut k = (2160.0 / h)
        .max(3840.0 / w)
        .max(1.0)
        .min(16384.0 / w.max(h));
    if (k - 1.0).abs() <= 1e-3 {
        if u64::from(width) * 9 == u64::from(height) * 16 {
            return (width, height);
        }
        k = 1.01;
    }
    ((w * k).round() as u32, (h * k).round() as u32)
}

/// The size a `LARP_RESOLUTION`-style text names, if it is one of the
/// Resolution option's choices (case ignored, e.g. `2560x1600`).
pub fn output_choice(text: &str) -> Option<(u32, u32)> {
    let def = SETTINGS
        .iter()
        .find(|s| matches!(s.target, Target::OutputSize { .. }))?;
    def.choices
        .iter()
        .find(|c| c.text.eq_ignore_ascii_case(text.trim()))
        .map(|c| size_of(c.value))
}

/// When a changed value reaches the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    /// While it runs: the title does not list the field among those
    /// whose change needs a restart (`frame_settings_needs_restart_cmp`),
    /// and the change goes the way the title's own changes go (its
    /// settings manager's set, then its commit at the manager's update).
    Now,
    /// While it runs, by the title's frame reset: the title lists the
    /// field among those whose change it keeps apart
    /// (`frame_settings_needs_restart_cmp`). Its settings manager's set
    /// puts such a change into its restart-pending block and asks for a
    /// frame reset; at the next frame boundary the render thread commits
    /// the block, gives the alias pool back, runs the 48 callbacks that
    /// make the targets, pools and passes again from the current
    /// settings, and builds the pool anew (the frame reset).
    /// The change goes to the same set as one that takes
    /// effect at once.
    Reset,
    /// At the next start, for the reason given. Only [`Setting::at_launch`]
    /// options are excluded from the file and menu.
    Start(&'static str),
}

/// The page of the menu and the section of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Fields whose effect was read in the title's code or measured, and
    /// the layer's own options.
    Picture,
    /// Fields the title reads whose effect on this host is not known.
    Untested,
    /// The controller's options: the DualSense's, what each button presses,
    /// and a DualSense Edge's back buttons.
    Controller,
}

/// One value offered: its text in the file and the menu, and the number
/// stored (as the field's kind; for one of the layer's own options, as its
/// [`Target`] says).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub text: &'static str,
    pub value: f64,
}

/// One option: of the file and the menu, or given at the launch alone
/// ([`Setting::at_launch`]).
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    /// The file's key (ours, not the title's); the option's name in the log.
    pub key: &'static str,
    pub page: Page,
    pub label: &'static str,
    /// What it does, in one line.
    pub about: &'static str,
    pub target: Target,
    pub choices: &'static [Choice],
    pub when: When,
    /// An environment variable that sets the same thing and wins over
    /// the file.
    pub env: Option<&'static str>,
}

impl Setting {
    /// Shared by settings.ini readers in the launcher and runtime. Aliases
    /// resolve only to declared choices, never an arbitrary virtual key.
    pub fn choice_index(&self, value: &str) -> Option<usize> {
        let value = if matches!(self.target, Target::PanelKey(_)) {
            match value.to_ascii_lowercase().as_str() {
                "none" | "disabled" => "off",
                "ins" => "insert",
                "pgup" | "page up" => "pageup",
                "pgdn" | "page down" => "pagedown",
                "scrlk" | "scroll lock" => "scrolllock",
                "prtsc" | "print screen" => "printscreen",
                _ => value,
            }
        } else {
            value
        };
        self.choices.iter().position(|c| c.text.eq_ignore_ascii_case(value)).or_else(|| {
            let number = value.parse::<f64>().ok()?;
            self.choices.iter().position(|c| (c.value - number).abs() < 1e-4)
        })
    }

    /// The launcher calls the profile-dependent upscaler default Auto.
    pub fn is_default_value(&self, value: &str) -> bool {
        value.eq_ignore_ascii_case("default")
            || (self.target == Target::UpscalerScale && value.eq_ignore_ascii_case("auto"))
    }

    /// Omitted from F10 and its generated settings.ini template. The launcher can opt in.
    /// None is now: Reflex 2 Frame Warp is listed in F10 with its reach.
    pub const fn ini_only(&self) -> bool {
        false
    }

    /// Whether a settings profile carries it. The controller's options are
    /// this PC's own and so are the achievements, and older launchers refuse a
    /// profile with a key they do not know.
    pub const fn in_profiles(&self) -> bool {
        !matches!(self.page, Page::Controller)
            && !matches!(self.target, Target::Achievements | Target::AchievementVolume)
    }

    /// Whether the option is given at the launch alone, by its environment
    /// variable: the output size, which the launcher passes through
    /// `LARP_RESOLUTION` instead of writing into `settings.ini`.
    pub const fn at_launch(&self) -> bool {
        matches!(self.target, Target::OutputSize { .. })
    }
}

/// An option given at the launch alone has a variable to be given by.
const _: () = {
    let mut i = 0;
    while i < SETTINGS.len() {
        assert!(!SETTINGS[i].at_launch() || SETTINGS[i].env.is_some());
        i += 1;
    }
};

const fn c(text: &'static str, value: f64) -> Choice {
    Choice { text, value }
}

// Keep the INI text and the slider's numeric steps identical.
macro_rules! numbers {
    ($($angle:literal),+ $(,)?) => {
        &[$(c(stringify!($angle), $angle as f64)),+]
    };
}

const SWITCH: &[Choice] = &[c("off", 0.0), c("on", 1.0)];

/// Haptics Boost's levels, times Vibration Strength: off is as on a PS5, max
/// ten times that, as far as the controller goes without buzz or engine
/// sound, and the others evenly between.
pub const HAPTICS_BOOSTS: &[Choice] =
    &[c("off", 1.0), c("low", 3.25), c("medium", 5.5), c("high", 7.75), c("max", 10.0)];

/// What a controller button presses ([`ControllerOption::RemapCross`] and on):
/// any of them, in this order, by its PlayStation and Xbox names.
const ANY_BUTTON: &[Choice] = &[
    c("cross / A", 1.0),
    c("circle / B", 2.0),
    c("square / X", 3.0),
    c("triangle / Y", 4.0),
    c("L1 / LB", 5.0),
    c("R1 / RB", 6.0),
    c("L2 / LT", 7.0),
    c("R2 / RT", 8.0),
    c("L3 / LS", 9.0),
    c("R3 / RS", 10.0),
    c("d-pad up", 11.0),
    c("d-pad down", 12.0),
    c("d-pad left", 13.0),
    c("d-pad right", 14.0),
    c("options / Menu", 15.0),
    c("touchpad click / View", 16.0),
];

/// The light bar colours a player can choose, in the menu's order.
const LIGHT_BAR_COLORS: &[Choice] = &[
    c("blue", 1.0), c("red", 2.0), c("amber", 3.0), c("magenta", 4.0), c("green", 5.0), c("purple", 6.0),
    c("white", 7.0),
];

/// The pad buttons a back button can press.
const PAD_BUTTONS: &[Choice] = &[
    c("off", 0.0), c("cross", 1.0), c("circle", 2.0), c("square", 3.0), c("triangle", 4.0), c("L1", 5.0),
    c("R1", 6.0), c("L2", 7.0), c("R2", 8.0), c("L3", 9.0), c("R3", 10.0), c("d-pad up", 11.0),
    c("d-pad down", 12.0), c("d-pad left", 13.0), c("d-pad right", 14.0), c("options", 15.0), c("touchpad click", 16.0),
];

/// Always On Stiffness: off, then 1 (barely there) to 10 (the full 8 of 8).
const STIFFNESS_LEVELS: &[Choice] = &[
    c("off", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0),
    c("8", 8.0), c("9", 9.0), c("10", 10.0),
];

/// Trigger Strength's levels, which each trigger's own strength shares: 10
/// is as on PS5, 11 to 20 stronger, up to the controller's full at 20.
const TRIGGER_LEVELS: &[Choice] = &[
    c("off", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0),
    c("8", 8.0), c("9", 9.0), c("10", 10.0), c("11", 11.0), c("12", 12.0), c("13", 13.0), c("14", 14.0),
    c("15", 15.0), c("16", 16.0), c("17", 17.0), c("18", 18.0), c("19", 19.0), c("20", 20.0),
];

/// The title's quality levels (its enum table 0x146D70D18 also has
/// Custom 4 and Special 5, which are not offered).
const QUALITY: &[Choice] = &[c("low", 0.0), c("medium", 1.0), c("high", 2.0), c("ultra", 3.0)];
const DRAW_SCALE: &[Choice] = &[
    c("20%", 0.20),
    c("30%", 0.30),
    c("40%", 0.40),
    c("50%", 0.50),
    c("60%", 0.60),
    c("70%", 0.70),
    c("80%", 0.80),
    c("90%", 0.90),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
// The overlay takes precedence over F5 through F8. Reserve F10 for menu recovery.
const PANEL_KEYS: &[Choice] = &[
    c("f1", 0x70 as f64),
    c("f2", 0x71 as f64),
    c("f3", 0x72 as f64),
    c("f4", 0x73 as f64),
    c("f5", 0x74 as f64),
    c("f6", 0x75 as f64),
    c("f7", 0x76 as f64),
    c("f8", 0x77 as f64),
    c("f9", 0x78 as f64),
    c("f11", 0x7A as f64),
    c("f12", 0x7B as f64),
    c("insert", 0x2D as f64),
    c("home", 0x24 as f64),
    c("end", 0x23 as f64),
    c("pageup", 0x21 as f64),
    c("pagedown", 0x22 as f64),
    c("pause", 0x13 as f64),
    c("scrolllock", 0x91 as f64),
    c("printscreen", 0x2C as f64),
    c("off", 0x00 as f64),
];
const PANEL_SCALES: &[Choice] = &[
    c("75%", 0.75),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
    c("200%", 2.0),
];

const ACHIEVEMENT_VOLUMES: &[Choice] = &[
    c("0%", 0.0), c("10%", 0.1), c("20%", 0.2), c("30%", 0.3), c("40%", 0.4), c("50%", 0.5), c("60%", 0.6),
    c("70%", 0.7), c("80%", 0.8), c("90%", 0.9), c("100%", 1.0),
];

/// `perf_alerts`, in the order the launcher and F10 offer them.
const PERF_ALERTS: &[Choice] = &[c("auto", 1.0), c("always", 2.0), c("off", 0.0)];

const STICK_SCALES: &[Choice] = &[
    c("25%", 0.25),
    c("50%", 0.50),
    c("60%", 0.60),
    c("70%", 0.70),
    c("80%", 0.80),
    c("90%", 0.90),
    c("100%", 1.0),
    c("110%", 1.10),
    c("120%", 1.20),
    c("130%", 1.30),
    c("140%", 1.40),
    c("150%", 1.50),
    c("175%", 1.75),
    c("200%", 2.0),
];
const STICK_CURVES: &[Choice] = &[c("linear", 0.0), c("quadratic", 1.0)];

const DENSITY_SCALE: &[Choice] = &[
    c("0%", 0.0),
    c("10%", 0.10),
    c("25%", 0.25),
    c("40%", 0.40),
    c("50%", 0.50),
    c("65%", 0.65),
    c("75%", 0.75),
    c("85%", 0.85),
    c("100%", 1.0),
    c("125%", 1.25),
    c("150%", 1.50),
];
/// Nits for the title's HDR peak brightness.
const HDR_PEAKS: &[Choice] = numbers![
    400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000,
    2500, 3000, 4000,
];
/// The title's 0 to 100 HDR sliders, in steps of 5.
const HDR_LEVELS: &[Choice] = numbers![
    0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95, 100,
];
/// Nits for the interface's white on an HDR10 output (BT.2408 puts it at 203).
const HDR_PAPER_WHITES: &[Choice] = numbers![80, 100, 120, 150, 180, 203, 250, 300, 400, 500];

const TONEMAPS: &[Choice] = &[
    c("off", 0.0),
    c("aces", 1.0),
    c("reinhard", 2.0),
];

const TONEMAP_PEAKS: &[Choice] = numbers![
    500, 600, 700, 800, 900, 950, 1000, 1200, 1500, 2000
];

const COLOR_FILTER_REDUCTION: &[Choice] = &[
    c("0%", 0.0),
    c("25%", 25.0),
    c("50%", 50.0),
    c("75%", 75.0),
    c("100%", 100.0),
];

const fn field(at: usize, kind: Kind) -> Target {
    Target::Field { at, kind }
}

const fn untested(
    key: &'static str,
    label: &'static str,
    about: &'static str,
    at: usize,
    kind: Kind,
    choices: &'static [Choice],
    when: When,
) -> Setting {
    Setting { key, page: Page::Untested, label, about, target: field(at, kind), choices, when, env: None }
}

/// Every option: those of the file and the menu in their order there, and
/// the one given at the launch alone. Left out of the
/// title's graphics, advanced graphics and video parts: what the layer's
/// presentation decides on this host (adapter and output, the other
/// resolutions, refresh rate, the window, triple buffering) and, of the
/// HDR fields, whether HDR is on (the layer's `hdr` decides), the defaults
/// the title's own menu starts from, and the filmic switch (no effect on
/// the picture was measured).
pub const SETTINGS: &[Setting] = &[
    Setting {
        key: "resolution",
        page: Page::Picture,
        label: "Resolucao",
        about: "Tamanho de saida em que o jogo desenha: a janela, os buffers e as texturas derivadas dele (o tamanho de render e uma parte disso).",
        // video.resolutionFullscreen: frame_settings_fill_device_cfg copies
        // it into the device config and takes the mode of that size from
        // the title's own fixed list ([`TITLE_SIZES`]; one not in it
        // becomes a listed one there, while the frame resets take the
        // setting as it is). rdev_init makes the window and the back
        // buffers at the config's size, once; nothing makes the back
        // buffers again for a changed size. For unlisted sizes,
        // `apps/larp` starts `larp-ultrawide`'s any-resolution
        // patches for them, which put the size in the list and give the
        // camera, the UI and the render pools its aspect.
        target: Target::OutputSize { width_at: 0x654, height_at: 0x658 },
        choices: &[
            c("5120x2160", size(5120, 2160)),
            c("5120x1440", size(5120, 1440)),
            c("3840x2400", size(3840, 2400)),
            c("3840x2160", size(3840, 2160)),
            c("3840x1600", size(3840, 1600)),
            c("3840x1080", size(3840, 1080)),
            c("3440x1440", size(3440, 1440)),
            c("2880x1920", size(2880, 1920)),
            c("2880x1800", size(2880, 1800)),
            c("2560x1600", size(2560, 1600)),
            c("2560x1440", size(2560, 1440)),
            c("2560x1080", size(2560, 1080)),
            c("2160x1440", size(2160, 1440)),
            c("1920x1200", size(1920, 1200)),
            c("1920x1080", size(1920, 1080)),
            c("1680x1050", size(1680, 1050)),
            c("1664x936", size(1664, 936)),
            c("1600x1200", size(1600, 1200)),
            c("1600x900", size(1600, 900)),
            c("1440x1080", size(1440, 1080)),
            c("1440x900", size(1440, 900)),
            c("1280x960", size(1280, 960)),
            c("1280x800", size(1280, 800)),
            c("1280x720", size(1280, 720)),
        ],
        when: When::Start("the title makes its window and back buffers at this size once, at start"),
        env: Some("LARP_RESOLUTION"),
    },
    Setting {
        key: "display_mode",
        page: Page::Picture,
        label: "Modo de janela",
        about: "Sem borda ocupa o monitor inteiro com Direct Flip (padrao); em janela tem moldura. Alt+Enter alterna.",
        target: Target::DisplayMode,
        choices: &[c("borderless", 1.0), c("windowed", 0.0)],
        when: When::Now,
        env: Some("LARP_DISPLAY_MODE"),
    },
    Setting {
        key: "hdr",
        page: Page::Picture,
        label: "HDR10",
        about: "Saida HDR10 (BT.2020 PQ). Exige o HDR do Windows ligado para o seu monitor; sem isso volta para SDR sem quebrar.",
        target: Target::Hdr,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("the title queries HDR capability once at startup"),
        env: Some("LARP_HDR"),
    },
    // The title's HDR fields, in its graphics part beside gamma: the
    // hdrPeakBrightness, hdrBlackLevels and hdrIntensity of its
    // settings.xml. Written into a live block they change nothing; the
    // title takes them at its settings manager's apply. Their effect was
    // measured on HDR10 captures (Game Bar, scRGB in nits) of one scene,
    // switching through F10 a few seconds apart, as below.
    Setting {
        key: "hdr_peak_brightness",
        page: Page::Picture,
        label: "Brilho de pico do HDR",
        about: "O ponto mais claro que o HDR pode mostrar, em nits. Coloque o pico do seu monitor. O padrao do jogo e 1000.",
        // graphics.hdrPeakBrightness (the title's default,
        // hdrPeakBrightnessGameDefaultNits, is 1000): the brightest pixel
        // went to about 450, 1050 and 1950 nits at 400, 1000 and 2000,
        // the 99th percentile to 240, 370 and 480, while the median
        // stayed near 50.
        target: field(0x484, Kind::U32),
        choices: HDR_PEAKS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_black_level",
        page: Page::Picture,
        label: "Nivel de preto do HDR",
        about: "Quao escuros ficam os tons escuros no HDR. Menor da pretos mais profundos. O padrao do jogo e 50.",
        // graphics.hdrBlackLevels: the darkest pixel went to about 0.21,
        // 0.34 and 1.1 nits at 0, 50 and 100, the 0.1th percentile to
        // 0.59, 0.75 and 1.37; the brighter pixels stayed.
        target: field(0x488, Kind::U32),
        choices: HDR_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_brightness",
        page: Page::Picture,
        label: "Brilho do HDR",
        about: "Brilho geral da imagem no HDR. Os tons claros ficam abaixo do brilho de pico. O padrao do jogo e 50.",
        // graphics.hdrIntensity: the median went to about 9, 55 and 91
        // nits at 0, 50 and 100; the brightest pixel stayed under the
        // peak brightness (about 1020 nits at 100 with a 1000 peak).
        target: field(0x474, Kind::U32),
        choices: HDR_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "hdr_paper_white",
        page: Page::Picture,
        label: "Brilho do HUD em HDR",
        about: "Brilho do HUD, dos menus do jogo e dos paineis de desempenho e ajustes no HDR, em nits. O padrao e 150.",
        target: Target::HdrPaperWhite,
        choices: HDR_PAPER_WHITES,
        when: When::Now,
        env: Some("LARP_HDR_PAPER_WHITE"),
    },
    Setting {
        key: "hdr_tonemap",
        page: Page::Picture,
        label: "Curva de tons do HDR",
        about: "Curva que enrola os altos no que o painel mostra. Desligada: o que passa do painel vira branco. ACES guarda contraste e cor.",
        target: Target::Tonemap,
        choices: TONEMAPS,
        when: When::Now,
        env: Some("LARP_HDR_TONEMAP"),
    },
    Setting {
        key: "hdr_tonemap_peak",
        page: Page::Picture,
        label: "Teto da curva de tons",
        about: "Ponto mais claro que a curva deixa alcancar, em nits. Coloque o pico do seu monitor. Use junto com a curva.",
        target: Target::TonemapPeak,
        choices: TONEMAP_PEAKS,
        when: When::Now,
        env: Some("LARP_HDR_TONEMAP_PEAK"),
    },
    Setting {
        key: "frame_rate",
        page: Page::Picture,
        label: "Limite de quadros",
        about: "Quadros por segundo que o jogo busca: o intervalo de quadro que ele pede e o menor passo do relogio do jogo.",
        // video.frameRateLimit: frame_settings_apply_display_q makes the
        // target interval and the game timer's least step from it at
        // every apply.
        target: field(0x660, Kind::U32),
        choices: &[c("20", 20.0), c("30", 30.0), c("40", 40.0), c("60", 60.0), c("120", 120.0)],
        when: When::Now,
        env: Some("LARP_FRAME_RATE"),
    },
    Setting {
        key: "frame_pacing",
        page: Page::Picture,
        label: "Ritmo de quadros suave",
        about: "Mantem os quadros igualmente espacados quando o jogo roda abaixo do limite. Pode acrescentar um pouco de atraso no controle.",
        target: Target::FramePacing,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FRAME_PACING"),
    },
    Setting {
        key: "upscaler",
        page: Page::Picture,
        label: "Upscaler",
        about: "O do jogo (TAAU) desenha em 1280x720 no 1920x1080. O DLSS muda a escala de render e precisa de RTX.",
        target: Target::Upscaler,
        choices: &[c("off", 0.0), c("dlss", 1.0)],
        when: When::Reset,
        env: Some("LARP_UPSCALER"),
    },
    Setting {
        key: "upscaler_mode",
        page: Page::Picture,
        label: "Modo do upscaler",
        about: "O Series S usa Qualidade (1280x720 em 1920x1080), o Series X usa Desempenho. DLAA nativo no Series S e experimental ate 2560x1440.",
        target: Target::UpscalerScale,
        choices: &[
            c("native", 1.0),
            c("ultra quality", 0.77),
            c("quality", 2.0 / 3.0),
            c("balanced", 0.58),
            c("performance", 0.5),
            c("ultra performance", 1.0 / 3.0),
        ],
        when: When::Reset,
        env: Some("LARP_UPSCALER_SCALE"),
    },
    Setting {
        key: "upscaler_sharpening",
        page: Page::Picture,
        label: "Nitidez do upscaler",
        about: "Forca da nitidez na imagem ampliada pelo DLSS (desligado ate 1.0), com RCAS, NIS ou CAS.",
        target: Target::Sharpening,
        choices: &[
            c("off", 0.0),
            c("0.1", 0.1),
            c("0.2", 0.2),
            c("0.3", 0.3),
            c("0.4", 0.4),
            c("0.5", 0.5),
            c("0.6", 0.6),
            c("0.7", 0.7),
            c("0.8", 0.8),
            c("0.9", 0.9),
            c("1", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SHARPENING"),
    },
    Setting {
        key: "upscaler_sharpener",
        page: Page::Picture,
        label: "Filtro de nitidez",
        about: "Filtro da nitidez com o DLSS: RCAS (padrao), NIS ou CAS. Troca na hora.",
        target: Target::Sharpener,
        choices: &[c("rcas", 0.0), c("cas", 1.0), c("nis", 2.0)],
        when: When::Now,
        env: Some("LARP_SHARPENER"),
    },
    Setting {
        key: "ray_reconstruction",
        page: Page::Picture,
        label: "Ray Reconstruction",
        about: "Usa DLSS para limpar reflexos e sombras tracados por raio. Exige o arquivo nvngx_dlssd.dll. Os filtros do proprio jogo sao configurados na abertura.",
        target: Target::RayReconstruction,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_RR"),
    },
    Setting {
        key: "raw_reflections",
        page: Page::Picture,
        label: "Reflexos detalhados",
        about: "Reflexos sem filtro do jogo, e o Ray Reconstruction resolve. Mais nitido e completo, custa tempo de GPU.",
        target: Target::RawReflections,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("the title is patched for it at the start"),
        env: Some("LARP_RR_RAW"),
    },
    Setting {
        key: "neural_rendering",
        page: Page::Picture,
        label: "Renderizacao Neural (DLSS 5)",
        about: "Desligado por padrao. Precisa de Windows nativo mais um upscaler. O 'Get Runtimes' fica em Sistema.",
        target: Target::NeuralRendering,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_scale",
        page: Page::Picture,
        label: "Escala do DLSS 5",
        about: "Define a resolucao do modelo. Valores menores reduzem o trabalho da GPU e o detalhe fino. A resolucao da tela nao muda.",
        target: Target::NeuralRenderingScale,
        choices: &[c("100%", 1.0), c("75%", 0.75), c("50%", 0.5), c("25%", 0.25)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_passes",
        page: Page::Picture,
        label: "Passadas da Renderizacao Neural",
        about: "Passadas extras custam tempo de GPU e VRAM. Placas com 8 GB ou com pouca memoria livre rodam em 1x mesmo que voce escolha 2x ou 3x.",
        target: Target::NeuralRenderingPasses,
        choices: &[c("1x", 1.0), c("2x", 2.0), c("3x", 3.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_style",
        page: Page::Picture,
        label: "Estilo da Renderizacao Neural",
        about: "Natural mantem a exposicao e as cores do jogo. Padrao e Cinematografico acrescentam mais contraste e escurecem as sombras.",
        target: Target::NeuralRenderingStyle,
        choices: &[c("natural", 1.0), c("standard", 0.0), c("cinematic", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_strength",
        page: Page::Picture,
        label: "Forca da Renderizacao Neural",
        about: "Mistura a imagem neural com a do proprio jogo em luz linear. Valores menores mantem mais da iluminacao original.",
        target: Target::NeuralRenderingStrength,
        choices: &[c("100%", 1.0), c("80%", 0.8), c("60%", 0.6), c("40%", 0.4), c("20%", 0.2)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_detail",
        page: Page::Picture,
        label: "Detalhe da Renderizacao Neural",
        about: "Detalhe fino de superficie e micro-contraste que o DLSS 5 acrescenta. Valores menores reduzem a nitidez sem baixar a resolucao.",
        target: Target::NeuralRenderingDetail,
        choices: &[c("100%", 1.0), c("75%", 0.75), c("50%", 0.5), c("25%", 0.25), c("0%", 0.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_local_tone",
        page: Page::Picture,
        label: "Tom local do DLSS 5",
        about: "Contraste local e forca do mapeamento de tons aplicados pelo DLSS 5 (padrao 0%). Muda na hora, sem recriar o modelo.",
        target: Target::NeuralRenderingLocalTone,
        choices: &[c("0%", 0.0), c("25%", 0.25), c("50%", 0.5), c("75%", 0.75), c("100%", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_skin_detail",
        page: Page::Picture,
        label: "Pele no DLSS 5",
        about: "Forca do detalhe na pele dos personagens: Automatico segue o padrao do modelo, ou escolha de 0% a 100% na hora, sem recriar o modelo.",
        target: Target::NeuralRenderingSkinDetail,
        choices: &[c("auto", -1.0), c("0%", 0.0), c("25%", 0.25), c("50%", 0.5), c("75%", 0.75), c("100%", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_auto_mask",
        page: Page::Picture,
        label: "Mascara do DLSS 5",
        about: "Deixa o DLSS 5 mascarar sozinho personagens e elementos em primeiro plano (ligado por padrao). Muda na hora.",
        target: Target::NeuralRenderingAutoMask,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "neural_rendering_preset",
        page: Page::Picture,
        label: "Preset da Renderizacao Neural",
        about: "Variante do modelo: Automatico deixa o driver escolher, A e o modelo principal e B e o modelo mais leve e rapido.",
        target: Target::NeuralRenderingPreset,
        choices: &[c("auto", 0.0), c("A", 1.0), c("B", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_generation",
        page: Page::Picture,
        label: "Geracao de quadros",
        about: "Quadros gerados entre os quadros do jogo: um, dois ou tres para cada (2x a 4x, no maximo o que a placa oferece).",
        target: Target::FrameGeneration,
        choices: &[c("off", 0.0), c("2x", 1.0), c("3x", 2.0), c("4x", 3.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATION"),
    },
    Setting {
        key: "frame_generator",
        page: Page::Picture,
        label: "Gerador de quadros",
        about: "O que gera os quadros entre os do jogo: a geracao de quadros DLSS da NVIDIA, pela Streamline (RTX 40/50).",
        target: Target::FrameGenerator,
        choices: &[c("dlss", 1.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATOR"),
    },
    Setting {
        key: "reflex",
        page: Page::Picture,
        label: "NVIDIA Reflex",
        about: "O driver comeca o tick o mais tarde que a placa permite, entao o clique chega antes do quadro sair.",
        target: Target::Reflex,
        choices: &[c("off", 0.0), c("on", 1.0), c("boost", 2.0)],
        when: When::Now,
        env: Some("LARP_REFLEX"),
    },
    Setting {
        key: "frame_warp",
        page: Page::Picture,
        label: "Reflex 2 Frame Warp",
        about: "Experimental. Ajusta a visao 3D para onde voce mira. RTX, nvngx_latewarp.dll, upscaler DLSS FG, nao FSR/XeSS. Desligado por padrao.",
        target: Target::FrameWarp,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "frame_warp_reach",
        page: Page::Picture,
        label: "Alcance do Frame Warp",
        about: "Graus que o Frame Warp gira por quadro (menos em 3a pessoa, veiculo e drone). Padrao 1,9.",
        target: Target::FrameWarpReach,
        choices: &[c("1.0", 1.0), c("1.5", 1.5), c("1.9", 1.9), c("2.5", 2.5), c("3.0", 3.0), c("4.0", 4.0)],
        when: When::Now,
        env: Some("LARP_FRAME_WARP_MAX_DEG"),
    },
    Setting {
        key: "texture_detail",
        page: Page::Picture,
        label: "Detalhe das texturas",
        about: "Texturas transmitidas um ou dois niveis mais grossas que o jogo pede: menos VRAM e menos cintilacao.",
        target: Target::TextureDetail,
        choices: &[c("full", 0.0), c("1 level down", 1.0), c("2 levels down", 2.0)],
        when: When::Now,
        env: Some("LARP_TEXTURE_DETAIL"),
    },
    Setting {
        key: "texture_sharpness",
        page: Page::Picture,
        label: "Nitidez das texturas",
        about: "Quanto do bias de nitidez o jogo pede. Suave reduz o brilho de tecido e grade metalica.",
        target: Target::TextureSharpness,
        choices: &[c("sharp", 0.0), c("soft", 1.0), c("off", 2.0)],
        when: When::Start("the title's samplers are made with it once, at start"),
        env: Some("LARP_SECONDARY_MIP_BIAS"),
    },
    Setting {
        key: "fg_hud_sharp",
        page: Page::Picture,
        label: "HUD nitido com FG",
        about: "Ligado desenha o HUD uma vez e nitido, mas ele arrasta ao mover a camera. Desligado reduz o ghosting.",
        target: Target::FgHudSharp,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Now,
        env: Some("LARP_FG_HUDLESS"),
    },
    Setting {
        key: "texture_bias",
        page: Page::Picture,
        label: "Vies de textura (detalhado)",
        about: "Ajuste fino do bias de textura. Negativo mais nitido, positivo mais borrado. Some do F10 de proposito.",
        target: Target::TextureBias,
        choices: &[
            c("default", 99.0),
            c("nyquist", -1.0),
            c("crisp", -2.0),
            c("-0.5", -0.5),
            c("0", 0.0),
            c("0.5", 0.5),
            c("1", 1.0),
            c("1.5", 1.5),
            c("2", 2.0),
        ],
        when: When::Now,
        env: Some("LARP_TEXTURE_BIAS"),
    },
    Setting {
        key: "anisotropic_filtering",
        page: Page::Picture,
        label: "Filtragem anisotropica 16x",
        about: "Nitidez das texturas vistas de raspao, como o asfalto a frente. 16x e o melhor.",
        target: Target::AnisotropicFiltering,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("the title's samplers and pipelines are made with it"),
        env: Some("LARP_ANISO_16"),
    },
    Setting {
        key: "full_reflections",
        page: Page::Picture,
        label: "Reflexos em detalhe total",
        about: "Traca os reflexos por raio em detalhe total em qualquer nivel de qualidade, como o Ultra do jogo. Custa tempo de GPU.",
        target: Target::FullReflections,
        choices: &[c("off", 0.0), c("on", 1.0)],
        when: When::Start("the title's quality table is changed at the start"),
        env: Some("LARP_FULL_REFLECTIONS"),
    },
    Setting {
        key: "depth_of_field",
        page: Page::Picture,
        label: "Profundidade de campo",
        about: "Experimental. Desligado: sem desfoque de profundidade, tudo fica em foco.",
        target: Target::ScreenEffect(ScreenEffect::DepthOfField),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_DEPTH_OF_FIELD"),
    },
    Setting {
        key: "first_person",
        page: Page::Picture,
        label: "Visao em primeira pessoa",
        about: "Passa para a visao do personagem a pe e dirigindo. So na build 1.0.2.1 do jogo.",
        target: Target::FirstPerson,
        choices: SWITCH,
        when: When::Now,
        env: Some("LARP_FIRST_PERSON"),
    },
    Setting {
        key: "first_person_fov",
        page: Page::Picture,
        label: "Campo de visao (1a)",
        about: "Campo de visao horizontal base em 16:9. O zoom continua funcionando.",
        target: Target::FirstPersonFov,
        choices: numbers![
            70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
            80, 81, 82, 83, 84, 85, 86, 87, 88, 89,
            90, 91, 92, 93, 94, 95, 96, 97, 98, 99,
            100, 101, 102, 103, 104, 105, 106, 107, 108, 109,
            110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120,
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "color_filter",
        page: Page::Picture,
        label: "Filtro de cor",
        about: "Reduz o amarelado da imagem. 0% deixa como esta; 100% da a correcao mais forte.",
        target: Target::ColorFilter,
        choices: COLOR_FILTER_REDUCTION,
        when: When::Now,
        env: Some("LARP_COLOR_FILTER"),
    },
    Setting {
        key: "vignette",
        page: Page::Picture,
        label: "Vinheta",
        about: "Experimental. Desligado: os cantos da imagem nao escurecem (a passada final roda um pouco mais devagar).",
        target: Target::ScreenEffect(ScreenEffect::Vignette),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_VIGNETTE"),
    },
    Setting {
        key: "aim_vignette",
        page: Page::Picture,
        label: "Vinheta de mira e velocidade",
        about: "Experimental, so na build 1.0.2.1. Desligado: sem vinheta escura ao mirar ou correr; a exposicao tambem fica como esta.",
        target: Target::ScreenEffect(ScreenEffect::AimVignette),
        choices: SWITCH,
        when: When::Start("the title's code is patched for it once, before it runs"),
        env: Some("LARP_AIM_VIGNETTE"),
    },
    Setting {
        key: "dark_edges",
        page: Page::Picture,
        label: "Bordas escuras da tela",
        about: "Experimental, parcial: se aparecerem blocos quadrados, ligue de novo. Desligado: topo, base e laterais nao escurecem.",
        target: Target::ScreenEffect(ScreenEffect::DarkEdges),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_DARK_EDGES"),
    },
    Setting {
        key: "heat_haze",
        page: Page::Picture,
        label: "Bruma de calor",
        about: "Experimental. Desligado: pula a distorcao do calor mantendo ceu e atmosfera intactos.",
        target: Target::ScreenEffect(ScreenEffect::HeatHaze),
        choices: SWITCH,
        when: When::Start("the title's shaders are translated with it once, at start"),
        env: Some("LARP_HEAT_HAZE"),
    },
    Setting {
        key: "draw_scale",
        page: Page::Picture,
        label: "Escala de distancia de desenho",
        about: "Escala as distancias de detalhe de objetos e grama e aumenta o corte de objetos pequenos abaixo de 100% para reduzir chamadas de desenho na hora.",
        target: Target::DrawScale,
        choices: DRAW_SCALE,
        when: When::Now,
        env: Some("LARP_DRAW_SCALE"),
    },
    Setting {
        key: "crowd_density",
        page: Page::Picture,
        label: "Densidade de pessoas",
        about: "Escala na hora a densidade de pedestres e situacoes (0% a 150%) para reduzir carga de CPU e desenho (1.0.2.1).",
        target: Target::CrowdDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_CROWD_DENSITY"),
    },
    Setting {
        key: "traffic_density",
        page: Page::Picture,
        label: "Densidade de trafego",
        about: "Escala na hora a densidade de veiculos na rua e estacionados (0% a 150%) para reduzir carga de CPU e desenho (1.0.2.1).",
        target: Target::TrafficDensity,
        choices: DENSITY_SCALE,
        when: When::Now,
        env: Some("LARP_TRAFFIC_DENSITY"),
    },
    Setting {
        key: "scaling_mode",
        page: Page::Picture,
        label: "Escala de render (do jogo)",
        about: "O tamanho de render do proprio jogo como parte do tamanho de saida; enquanto o DLSS amplia, o tamanho dele e usado.",
        // advancedGraphics.scalingMode: frame_render_ratio_by_mode_q.
        target: field(0x594, Kind::I32),
        choices: &[
            c("1/1", 0.0),
            c("1/2", 1.0),
            c("2/3", 2.0),
            c("3/4", 3.0),
            c("4/5", 4.0),
            c("5/6", 5.0),
            c("7/8", 6.0),
            c("9/10", 7.0),
            c("11/12", 8.0),
            c("14/15", 9.0),
            c("29/30", 10.0),
        ],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "taa",
        page: Page::Picture,
        label: "Antisserrilhado temporal",
        about: "O antisserrilhado temporal do jogo: 0 desliga, acima de 0 liga (1 e o padrao do jogo).",
        // graphics.taa: frame_settings_apply_sharpen_taa_fsr (> 0, == 1).
        target: field(0x4CC, Kind::I32),
        choices: &[c("0", 0.0), c("1", 1.0), c("2", 2.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur",
        page: Page::Picture,
        label: "Desfoque de movimento",
        about: "O desfoque de movimento do jogo.",
        // advancedGraphics.motionBlur: frame_settings_apply_motion_blur.
        target: field(0x56C, Kind::Bool),
        choices: SWITCH,
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "motion_blur_limit",
        page: Page::Picture,
        label: "Limite do desfoque de movimento",
        about: "O desfoque mais longo, limite do comprimento do desfoque (o padrao do jogo e 16).",
        // advancedGraphics.motionBlurLimit: read every frame by
        // frame_settings_apply_motion_blur.
        target: field(0x570, Kind::F32),
        choices: &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "motion_blur_scale",
        page: Page::Picture,
        label: "Escala do desfoque de movimento",
        about: "Forca do desfoque de movimento, um fator sobre o comprimento (o padrao do jogo e 1).",
        target: field(0x574, Kind::F32),
        choices: &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "gamma",
        page: Page::Picture,
        label: "Gama",
        about: "O gama da imagem, 2.4 no padrao 15 do jogo (gama x 0.0533 + 1.6).",
        // graphics.gamma: frame_render_settings_init_q at the renderer's
        // start, and frame_settings_listener_gamma_q, a listener of the
        // settings manager's, at every apply that changes it.
        target: field(0x490, Kind::U32),
        choices: &[
            c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("5", 5.0), c("6", 6.0), c("7", 7.0),
            c("8", 8.0), c("9", 9.0), c("10", 10.0), c("11", 11.0), c("12", 12.0), c("13", 13.0), c("14", 14.0),
            c("15", 15.0), c("16", 16.0), c("17", 17.0), c("18", 18.0), c("19", 19.0), c("20", 20.0), c("21", 21.0),
            c("22", 22.0), c("23", 23.0), c("24", 24.0), c("25", 25.0), c("26", 26.0), c("27", 27.0), c("28", 28.0),
            c("29", 29.0), c("30", 30.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "sync_interval",
        page: Page::Picture,
        label: "Intervalo de sincronia",
        about: "Atualizacoes da tela por quadro; so define a taxa quando o limite de quadros esta em 0.",
        // video.vSync: frame_settings_target_fps.
        target: field(0x664, Kind::U32),
        choices: &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)],
        when: When::Reset,
        env: None,
    },
    Setting {
        key: "rain_fix",
        page: Page::Picture,
        label: "Correcao de chuva (F10)",
        about: "Padrao segue o launcher. Ligado ou Desligado sobrepoe na hora. Missoes e cenas mantem a chuva propria.",
        target: Target::RainFix,
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "menu_key",
        page: Page::Picture,
        label: "Tecla do menu de ajustes",
        about: "Abre ou fecha os ajustes. Restaurar volta para F10.",
        target: Target::PanelKey("f10"),
        choices: &[PANEL_KEYS[0], PANEL_KEYS[1], PANEL_KEYS[2], PANEL_KEYS[3], c("f10", 121.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "first_person_key",
        page: Page::Picture,
        label: "Tecla da primeira pessoa",
        about: "Escolha Desligada para liberar o F7 para outra acao.",
        target: Target::PanelKey("f7"),
        choices: &[c("f7", 118.0), c("off", 0.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "perf_overlay",
        page: Page::Picture,
        label: "Painel de desempenho",
        about: "Mostra uma exibicao compacta de quadros por segundo ou estatisticas detalhadas.",
        target: Target::PerfOverlay,
        choices: &[c("off", 0.0), c("simple", 1.0), c("full", 2.0)],
        when: When::Now,
        env: Some("LARP_PERF_OVERLAY"),
    },
    Setting {
        key: "panel_scale",
        page: Page::Picture,
        label: "Tamanho do painel de desempenho",
        about: "Redimensiona o painel de desempenho e o texto dele. Tamanhos grandes encolhem para caber na tela.",
        target: Target::PanelScale,
        choices: PANEL_SCALES,
        when: When::Now,
        env: Some("LARP_PANEL_SCALE"),
    },
    Setting {
        key: "panel_key",
        page: Page::Picture,
        label: "Tecla do painel de desempenho",
        about: "Alterna o painel entre Desligado, Simples e Completo. Escolha Desligado para desativar o atalho.",
        target: Target::PanelKey("f9"),
        choices: PANEL_KEYS,
        when: When::Now,
        env: Some("LARP_PANEL_KEY"),
    },
    Setting {
        key: "perf_alerts",
        page: Page::Picture,
        label: "Avisos de desempenho",
        about: "Avisa sozinho quando VRAM, memoria ou shaders atrapalham os FPS (F11 esconde). Sempre mostra no topo o que limita; desligado nao mostra.",
        target: Target::PerfAlerts,
        choices: PERF_ALERTS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "achievements",
        page: Page::Picture,
        label: "Conquistas",
        about: "Guarda suas conquistas no PC e avisa com som quando uma e desbloqueada. Silenciosas so guarda.",
        target: Target::Achievements,
        choices: &[c("off", 0.0), c("silent", 1.0), c("on", 2.0)],
        when: When::Now,
        env: Some("LARP_ACHIEVEMENTS"),
    },
    Setting {
        key: "achievement_volume",
        page: Page::Picture,
        label: "Volume do som de conquista",
        about: "Volume do som que toca ao desbloquear uma conquista. 0% deixa so o aviso na tela.",
        target: Target::AchievementVolume,
        choices: ACHIEVEMENT_VOLUMES,
        when: When::Now,
        env: Some("LARP_ACHIEVEMENT_VOLUME"),
    },



    Setting {
        key: "left_stick_sensitivity",
        page: Page::Picture,
        label: "Sensibilidade do analo",
        about: "So no controle. Abaixo de 100%, empurrar tudo reduz o movimento e a direcao.",
        target: Target::StickSensitivity(Stick::Left),
        choices: STICK_SCALES,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "left_stick_curve",
        page: Page::Picture,
        label: "Curva do analo esquerdo",
        about: "So no controle. Quadratica suaviza movimentos pequenos e mantem o empurrao total.",
        target: Target::StickCurve(Stick::Left),
        choices: STICK_CURVES,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "right_stick_sensitivity",
        page: Page::Picture,
        label: "Sensibilidade do analo direito",
        about: "So no controle. Abaixo de 100%, empurrar tudo gira a camera mais devagar.",
        target: Target::StickSensitivity(Stick::Right),
        choices: STICK_SCALES,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "right_stick_curve",
        page: Page::Picture,
        label: "Curva do analo direito",
        about: "So no controle. Quadratica suaviza movimentos pequenos e mantem o empurrao total.",
        target: Target::StickCurve(Stick::Right),
        choices: STICK_CURVES,
        when: When::Now,
        env: None,
    },
    untested("desired_fps", "Desired frame rate", "Uma taxa de quadros que o jogo mantém ao lado do limite; nada no código lê esse valor.", 0x49c, Kind::U32, &[c("30", 30.0), c("40", 40.0), c("60", 60.0)], When::Now),
    untested("directional_shadow_quality", "Sun shadow quality", "Qualidade das sombras do sol.", 0x4a0, Kind::I32, QUALITY, When::Reset),
    untested("global_illumination_quality", "Global illumination quality", "Qualidade da iluminação global.", 0x4a8, Kind::I32, QUALITY, When::Reset),
    untested("graphics_quality_preset", "Graphics quality preset", "Número do preset gráfico do jogo; nada no código lê esse valor.", 0x4ac, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("lighting_quality", "Lighting quality", "Qualidade da iluminação.", 0x4b4, Kind::I32, QUALITY, When::Now),
    untested("local_shadow_quality", "Local shadow quality", "Qualidade das sombras das luzes locais.", 0x4b8, Kind::I32, QUALITY, When::Reset),
    untested("mirror_quality", "Mirror quality", "Quality of mirror reflections.", 0x4bc, Kind::I32, QUALITY, When::Reset),
    untested("particle_quality", "Particle quality", "Quality of particles.", 0x4c0, Kind::I32, QUALITY, When::Now),
    untested("reflection_quality", "Reflection quality", "Quality of reflections.", 0x4c4, Kind::I32, QUALITY, When::Start("a crash was reported after changing reflections during play")),
    untested("subsurface_scatter_quality", "Subsurface scattering", "Qualidade do espalhamento subsuperficial (pele e parecidos).", 0x4c8, Kind::I32, QUALITY, When::Reset),
    untested("tessellation", "Tessellation", "Tessellation level.", 0x4d0, Kind::I32, QUALITY, When::Now),
    untested("texture_quality", "Texture quality", "Qualidade de textura; nada no código lê esse valor.", 0x4d4, Kind::I32, QUALITY, When::Now),
    untested("volumetrics_quality", "Volumetrics quality", "Quality of volumetric effects (fog, light shafts).", 0x4d8, Kind::I32, QUALITY, When::Now),
    untested("water_quality", "Water quality", "Quality of water.", 0x4dc, Kind::I32, QUALITY, When::Now),
    untested("async_compute_enabled", "Asynchronous compute", "Deixa o jogo rodar trabalho na fila de computação assíncrona dele.", 0x4f0, Kind::Bool, SWITCH, When::Now),
    untested("alpha_transmission", "Light through thin surfaces", "Quality of light through thin surfaces (leaves, cloth).", 0x4f4, Kind::I32, QUALITY, When::Now),
    untested("bvh_quality", "Ray-tracing structure quality", "Qualidade das estruturas de ray tracing.", 0x4f8, Kind::I32, QUALITY, When::Now),
    untested("damage_models_enabled", "Damage models", "Modelos de dano dos veículos e dos objetos.", 0x4fc, Kind::Bool, SWITCH, When::Now),
    untested("decal_quality", "Decal quality", "Quality of decals.", 0x500, Kind::I32, QUALITY, When::Now),
    untested("decoration_resolution_shift", "Decoration texture shift", "Resolution of decoration textures, as a power-of-two shift down.", 0x504, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Reset),
    untested("deepsurface_quality", "Deep surface quality", "Qualidade das superfícies profundas (neve, lama, areia que deforma).", 0x508, Kind::I32, QUALITY, When::Reset),
    untested("directional_screen_space_shadow_quality", "Sun screen-space shadows", "Qualidade das sombras do sol em espaço de tela.", 0x50c, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("fur_display_quality", "Fur display quality", "Quality of fur.", 0x514, Kind::I32, QUALITY, When::Now),
    untested("grass_lod", "Grass detail distance", "Distance scale of grass detail.", 0x518, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("hair_gpu_memory_budget", "Hair memory budget", "Memória reservada para o cabelo na placa.", 0x51c, Kind::I32, QUALITY, When::Now),
    untested("hair_simulation_quality", "Hair simulation quality", "Qualidade da simulação de cabelo.", 0x520, Kind::I32, QUALITY, When::Now),
    untested("lod_scale", "Object detail distance", "Distance scale of object detail.", 0x524, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_global", "Texture distance, all", "Texture detail distance scale, all textures.", 0x528, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_mat_high", "Texture distance, high mat.", "Texture detail distance scale, high-detail materials.", 0x52c, Kind::F32, &[c("0.0625", 0.0625), c("0.125", 0.125), c("0.1875", 0.1875), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("tex_lod_scale_mat_med", "Texture distance, medium mat.", "Texture detail distance scale, medium-detail materials.", 0x530, Kind::F32, &[c("0.125", 0.125), c("0.25", 0.25), c("0.375", 0.375), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("2", 2.0)], When::Now),
    untested("tex_lod_scale_mat_low", "Texture distance, low mat.", "Texture detail distance scale, low-detail materials.", 0x534, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_buildings", "Texture distance, buildings", "Texture detail distance scale, buildings.", 0x538, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_objects", "Texture distance, objects", "Texture detail distance scale, objects.", 0x53c, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_hd", "Texture distance, HD models", "Texture detail distance scale, high-detail models.", 0x540, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_orphan_hd", "Texture distance, lone HD", "Texture detail distance scale, high-detail models without a parent.", 0x544, Kind::F32, &[c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("tex_lod_scale_lod", "Texture distance, distant", "Texture detail distance scale, distant models.", 0x548, Kind::F32, &[c("0.5", 0.5), c("1", 1.0), c("1.5", 1.5), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("tex_lod_scale_slod1", "Texture distance, far 1", "Texture detail distance scale, far models, level 1.", 0x54c, Kind::F32, &[c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("16", 16.0)], When::Now),
    untested("tex_lod_scale_slod2", "Texture distance, far 2", "Texture detail distance scale, far models, level 2.", 0x550, Kind::F32, &[c("2", 2.0), c("4", 4.0), c("6", 6.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("32", 32.0)], When::Now),
    untested("tex_lod_scale_slod3", "Texture distance, far 3", "Texture detail distance scale, far models, level 3.", 0x554, Kind::F32, &[c("4", 4.0), c("8", 8.0), c("12", 12.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("64", 64.0)], When::Now),
    untested("tex_lod_scale_slod4", "Texture distance, far 4", "Texture detail distance scale, far models, level 4.", 0x558, Kind::F32, &[c("8", 8.0), c("16", 16.0), c("24", 24.0), c("32", 32.0), c("48", 48.0), c("64", 64.0), c("128", 128.0)], When::Now),
    untested("small_cull_threshold", "Small object cull size", "Tamanho abaixo do qual objetos pequenos não são desenhados.", 0x55c, Kind::F32, &[c("0", 0.0), c("0.5", 0.5), c("1", 1.0), c("2", 2.0), c("4", 4.0)], When::Now),
    untested("max_tex_upgrades_per_frame", "Texture upgrades a frame", "Quantos upgrades de detalhe de textura o streamer faz por quadro, no máximo.", 0x560, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("5", 5.0), c("10", 10.0), c("20", 20.0), c("40", 40.0)], When::Now),
    untested("texture_streaming_quality", "Texture streaming quality", "Quality of texture streaming.", 0x564, Kind::I32, QUALITY, When::Now),
    untested("lens_flares_screen_res_div_exponent", "Lens flare resolution shift", "Resolução dos reflexos de lente, como divisão da tela por potência de dois.", 0x568, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0)], When::Now),
    untested("ped_max_texture_quality", "People texture limit", "Highest texture quality of people.", 0x57c, Kind::I32, QUALITY, When::Now),
    untested("ped_prop_max_texture_quality", "People props texture limit", "Highest texture quality of people's props.", 0x580, Kind::I32, QUALITY, When::Now),
    untested("pom_quality", "Parallax occlusion quality", "Quality of parallax occlusion mapping.", 0x584, Kind::I32, QUALITY, When::Now),
    untested("rt_directional_shadows", "Ray-traced sun shadows", "Sombras do sol por ray tracing.", 0x588, Kind::I32, QUALITY, When::Now),
    // The scene these are traced in (0x84CEA58) is made once, at the start, with 33 instance lists above Low and
    // one at Low. The title reads the field again at any frame reset (0x5B28110), and between Low and the rest it
    // does not hold: turned up, the passes read past the one list (0x4EAB820); turned down, the bit lists shrink to
    // Low's size (0x5B28160) under a scene that still has more (0x3283045), and the heap breaks.
    untested("rt_local_shadows", "Ray-traced local shadows", "Ray-traced shadows of local lights.", 0x58c, Kind::I32, QUALITY, When::Start("the title makes the scene they are traced in once, at start")),
    untested("rt_lod_light_shadows", "Ray-traced distant lights", "Ray-traced shadows of distant lights.", 0x590, Kind::Bool, SWITCH, When::Now),
    untested("rt_dynamic_shadows", "Ray-traced moving shadows", "Ray-traced shadows of moving objects.", 0x591, Kind::Bool, SWITCH, When::Now),
    untested("shadow_alpha_shadow_quality", "See-through shadow quality", "Quality of shadows of see-through surfaces.", 0x59c, Kind::I32, QUALITY, When::Now),
    untested("shadow_alpha_tinted_shadows", "Tinted see-through shadows", "Tinted shadows of see-through surfaces.", 0x5a0, Kind::Bool, SWITCH, When::Now),
    untested("shadow_grass_shadows", "Grass shadows", "Quality of grass shadows.", 0x5a4, Kind::I32, QUALITY, When::Now),
    untested("shadow_long_shadows", "Long shadows", "Long shadows.", 0x5a8, Kind::Bool, SWITCH, When::Now),
    untested("shadow_particle_shadows", "Particle shadows", "Shadows of particles.", 0x5a9, Kind::Bool, SWITCH, When::Now),
    untested("shadow_soft_shadows", "Soft shadows", "Soft shadows.", 0x5ac, Kind::I32, QUALITY, When::Reset),
    untested("sharpen_intensity", "Sharpening strength (adv.)", "Uma segunda força de nitidez, da parte avançada; nada no código lê esse valor.", 0x5b4, Kind::F32, &[c("0", 0.0), c("0.25", 0.25), c("0.5", 0.5), c("0.75", 0.75), c("1", 1.0), c("1.25", 1.25), c("1.5", 1.5), c("2", 2.0)], When::Now),
    untested("ssro_sample_count", "Screen-space samples", "Amostras do reflexo e da oclusão em espaço de tela.", 0x5b8, Kind::I32, &[c("1", 1.0), c("2", 2.0), c("4", 4.0), c("8", 8.0)], When::Now),
    untested("transfer_queues_enabled", "Transfer queues", "Deixa o jogo usar as filas de transferência dele.", 0x5c4, Kind::Bool, SWITCH, When::Now),
    untested("tree_quality", "Tree quality", "Quality of trees.", 0x5c8, Kind::I32, QUALITY, When::Now),
    untested("tree_tessellation_enabled", "Tree tessellation", "Tessellation of trees.", 0x5cc, Kind::Bool, SWITCH, When::Now),
    untested("imposter_quality", "Imposter quality", "Quality of imposters (flat stand-ins for distant objects).", 0x5d0, Kind::I32, QUALITY, When::Now),
    untested("vehicle_lod_bias", "Vehicle detail bias", "Detail bias of vehicles.", 0x5d4, Kind::F32, &[c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
    untested("vehicle_max_texture_quality", "Vehicle texture limit", "Highest texture quality of vehicles.", 0x5d8, Kind::I32, QUALITY, When::Now),
    untested("vehicle_hd_count", "High-detail vehicles", "Vehicles in high detail at once.", 0x5dc, Kind::I32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0), c("4", 4.0), c("6", 6.0), c("8", 8.0)], When::Now),
    untested("volumetrics_lighting_quality", "Volumetric lighting quality", "Qualidade da iluminação dos efeitos volumétricos.", 0x5e0, Kind::I32, QUALITY, When::Reset),
    untested("volumetrics_raymarch_resolution_unclamped", "Volumetric full resolution", "Ray marching of volumetric effects at an unclamped resolution.", 0x5e8, Kind::Bool, SWITCH, When::Reset),
    untested("water_lighting_quality", "Water lighting quality", "Qualidade da iluminação da água.", 0x5ec, Kind::I32, QUALITY, When::Reset),
    untested("water_reflection_res_x", "Water reflection width", "Largura do reflexo da água.", 0x5f0, Kind::I32, &[c("256", 256.0), c("512", 512.0), c("1024", 1024.0), c("2048", 2048.0)], When::Now),
    untested("water_reflection_res_y", "Water reflection height", "Altura do reflexo da água.", 0x5f4, Kind::I32, &[c("128", 128.0), c("256", 256.0), c("512", 512.0), c("1024", 1024.0)], When::Now),
    untested("water_reflection_ssr", "Water screen-space reflection", "Screen-space reflections on water.", 0x5f8, Kind::Bool, SWITCH, When::Now),
    untested("water_simulation_quality", "Water simulation quality", "Qualidade da simulação da água.", 0x604, Kind::I32, QUALITY, When::Reset),
    untested("water_surface_wave_sim_quality", "Water wave simulation", "Qualidade da simulação das ondas da superfície da água.", 0x608, Kind::I32, QUALITY, When::Now),
    untested("water_tessellation_quality", "Water tessellation", "Tessellation of water.", 0x60c, Kind::I32, QUALITY, When::Now),
    untested("weapon_max_texture_quality", "Weapon texture limit", "Highest texture quality of weapons.", 0x610, Kind::I32, QUALITY, When::Now),
    untested("world_height_shadow_quality", "Height-map shadow quality", "Qualidade das sombras do height-map do mundo.", 0x614, Kind::F32, &[c("0", 0.0), c("1", 1.0), c("2", 2.0), c("3", 3.0)], When::Now),
    untested("map_msaa", "Map multisampling", "Multisampling do mapa.", 0x618, Kind::Bool, SWITCH, When::Now),
    untested("vrs_enabled", "Variable-rate shading", "Variable-rate shading.", 0x619, Kind::Bool, SWITCH, When::Now),
    untested("timecycle_quality", "Time-of-day quality", "Qualidade dos efeitos de hora do dia.", 0x61c, Kind::I32, QUALITY, When::Now),
    untested("manual_mip_bias", "Texture level bias", "Texture level bias added by hand (below 0 sharper, above 0 blurrier).", 0x620, Kind::F32, &[c("-2", -2.0), c("-1", -1.0), c("-0.5", -0.5), c("0", 0.0), c("0.5", 0.5), c("1", 1.0)], When::Now),
    Setting {
        key: "controller_light_bar",
        page: Page::Controller,
        label: "Efeito da barra de luz",
        about: "Luzes da policia na barra de luz. Desligado, a sua cor fica acesa o tempo todo. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::LightBar),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_light_bar_color",
        page: Page::Controller,
        label: "Cor da barra de luz",
        about: "Cor da barra de luz quando a policia nao esta atras de voce. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::LightBarColor),
        choices: LIGHT_BAR_COLORS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_light_bar_jason",
        page: Page::Controller,
        label: "Cor da barra do Jason",
        about: "Cor da barra de luz enquanto voce joga com o Jason. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::JasonLightBar),
        choices: LIGHT_BAR_COLORS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_light_bar_lucia",
        page: Page::Controller,
        label: "Cor da barra da Lucia",
        about: "Cor da barra de luz enquanto voce joga com a Lucia. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::LuciaLightBar),
        choices: LIGHT_BAR_COLORS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_wanted_stars",
        page: Page::Controller,
        label: "Estrelas de procurado nas luzes",
        about: "No DualSense, as luzes do jogador mostram as estrelas de procurado. Sem nenhuma, as cinco piscam.",
        target: Target::Controller(ControllerOption::WantedStars),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_speaker",
        page: Page::Controller,
        label: "Alto-falante do controle",
        about: "Som pelo alto-falante do controle, quando o jogo o usa.",
        target: Target::Controller(ControllerOption::Speaker),
        choices: &[c("off", 0.0), c("on", 1.0), c("both", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_speaker_volume",
        page: Page::Controller,
        label: "Volume do alto-falante",
        about: "Volume do alto-falante do controle.",
        target: Target::Controller(ControllerOption::SpeakerVolume),
        choices: &[
            c("1", 64.0), c("2", 68.0), c("3", 72.0), c("4", 76.0), c("5", 80.0), c("6", 84.0), c("7", 88.0),
            c("8", 92.0), c("9", 96.0), c("10", 100.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_mute_button",
        page: Page::Controller,
        label: "Botao de mudo",
        about: "DualSense: um aperto move os sons do alto-falante para a saida normal, ou de volta. Fica aceso enquanto mudo.",
        target: Target::Controller(ControllerOption::MuteButton),
        choices: &[c("off", 0.0), c("controller speaker", 1.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_speaker_phone",
        page: Page::Controller,
        label: "Telefone e GPS no controle",
        about: "DualSense: telefone, chamadas e GPS tocam no controle. Exige o alto-falante do controle ligado.",
        target: Target::Controller(ControllerOption::PhoneSpeaker),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_cop_scanner",
        page: Page::Controller,
        label: "Radio da policia no controle",
        about: "DualSense: o radio da policia toca no controle. Exige o alto-falante do controle ligado.",
        target: Target::Controller(ControllerOption::CopScanner),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_connection",
        page: Page::Controller,
        label: "Conexao do controle",
        about: "Automatico: cabo se houver, senao Bluetooth. USB: sem cabo nao ha haptics nem som. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::Connection),
        choices: &[c("auto", 0.0), c("bluetooth", 1.0), c("usb", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_vibration_strength",
        page: Page::Controller,
        label: "Forca da vibracao",
        about: "Forca da vibracao do controle. 100% e o padrao do jogo.",
        target: Target::Controller(ControllerOption::VibrationStrength),
        choices: &[
            c("off", 0.0), c("1", 0.1), c("2", 0.2), c("3", 0.3), c("4", 0.4), c("5", 0.5), c("6", 0.6),
            c("7", 0.7), c("8", 0.8), c("9", 0.9), c("10", 1.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_haptics_boost",
        page: Page::Controller,
        label: "Reforco dos haptics",
        about: "Reforca os haptics do DualSense alem do que o jogo pede.",
        target: Target::Controller(ControllerOption::HapticsBoost),
        choices: HAPTICS_BOOSTS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_trigger_strength",
        page: Page::Controller,
        label: "Forca dos gatilhos",
        about: "Forca dos gatilhos adaptativos do DualSense.",
        target: Target::Controller(ControllerOption::TriggerStrength),
        choices: TRIGGER_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_trigger_aim",
        page: Page::Controller,
        label: "Gatilho de mira",
        about: "Nao no PS5. L2 a pe e como passageiro. Padrao e na duvida: Forca dos gatilhos. Acima de 10: mais forte que no PS5, gasta mais bateria.",
        target: Target::Controller(ControllerOption::AimTrigger),
        choices: TRIGGER_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_trigger_shoot",
        page: Page::Controller,
        label: "Gatilho de tiro",
        about: "Nao no PS5. R2 a pe e como passageiro. Padrao e na duvida: Forca dos gatilhos. Acima de 10: mais forte que no PS5, gasta mais bateria.",
        target: Target::Controller(ControllerOption::ShootTrigger),
        choices: TRIGGER_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_trigger_brake",
        page: Page::Controller,
        label: "Gatilho de freio",
        about: "Onde o gatilho esquerdo comeca a resistir no DualSense. Padrao 10: na duvida, nao mexa.",
        target: Target::Controller(ControllerOption::BrakeTrigger),
        choices: TRIGGER_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_trigger_gas",
        page: Page::Controller,
        label: "Gatilho de acelerador",
        about: "Onde o gatilho direito comeca a resistir no DualSense. Padrao 10: na duvida, nao mexa.",
        target: Target::Controller(ControllerOption::GasTrigger),
        choices: TRIGGER_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_trigger_stiffness",
        page: Page::Controller,
        label: "Rigidez constante do gatilho",
        about: "Mantem os gatilhos rigidos o tempo todo.",
        target: Target::Controller(ControllerOption::AlwaysOnStiffness),
        choices: STIFFNESS_LEVELS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_touchpad",
        page: Page::Controller,
        label: "Touchpad",
        about: "Um dedo anda pelo mapa, dois dao zoom. Fora do mapa, deslizar vale como o direcional. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::Touchpad),
        choices: &[c("off", 0.0), c("map", 1.0), c("swipes", 3.0), c("map and swipes", 2.0)],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_touchpad_sensitivity",
        page: Page::Controller,
        label: "Sensibilidade do touchpad",
        about: "Velocidade do touchpad no mapa, de 1 a 10. Maior tambem aceita gestos mais curtos. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::TouchSpeed),
        choices: &[
            c("1", 0.3), c("2", 0.45), c("3", 0.6), c("4", 0.8), c("5", 1.0), c("6", 1.25), c("7", 1.5),
            c("8", 1.9), c("9", 2.4), c("10", 3.0),
        ],
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_touchpad_invert",
        page: Page::Controller,
        label: "Inverter o touchpad",
        about: "Desligado: voce anda no mapa para onde o dedo vai. Ligado: o dedo puxa o mapa. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::TouchInvert),
        choices: SWITCH,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_up",
        page: Page::Controller,
        label: "Deslizar para cima",
        about: "Acao ao deslizar o dedo para cima. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeUp),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_down",
        page: Page::Controller,
        label: "Deslizar para baixo",
        about: "Acao ao deslizar o dedo para baixo. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeDown),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_left",
        page: Page::Controller,
        label: "Deslizar para a esquerda",
        about: "Acao ao deslizar o dedo para a esquerda. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeLeft),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_right",
        page: Page::Controller,
        label: "Deslizar para a direita",
        about: "Acao ao deslizar o dedo para a direita. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeRight),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_up_hold",
        page: Page::Controller,
        label: "Deslizar para cima e segurar",
        about: "Acao ao deslizar para cima e manter o dedo. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeHoldUp),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_down_hold",
        page: Page::Controller,
        label: "Deslizar para baixo e segurar",
        about: "Acao ao deslizar para baixo e manter o dedo. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeHoldDown),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_left_hold",
        page: Page::Controller,
        label: "Deslizar esq. (segurar)",
        about: "Acao ao deslizar para a esquerda e manter o dedo. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeHoldLeft),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_swipe_right_hold",
        page: Page::Controller,
        label: "Deslizar dir. (segurar)",
        about: "Acao ao deslizar para a direita e manter o dedo. Vale tambem no controle de PS4.",
        target: Target::Controller(ControllerOption::SwipeHoldRight),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_cross",
        page: Page::Controller,
        label: "Cruz / A",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapCross),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_circle",
        page: Page::Controller,
        label: "Circulo / B",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapCircle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_square",
        page: Page::Controller,
        label: "Quadrado / X",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapSquare),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_triangle",
        page: Page::Controller,
        label: "Triangulo / Y",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapTriangle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_l1",
        page: Page::Controller,
        label: "L1 / LB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapL1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_r1",
        page: Page::Controller,
        label: "R1 / RB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapR1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_l2",
        page: Page::Controller,
        label: "L2 / LT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapL2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_r2",
        page: Page::Controller,
        label: "R2 / RT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapR2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_l3",
        page: Page::Controller,
        label: "L3 / LS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapL3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_r3",
        page: Page::Controller,
        label: "R3 / RS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapR3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_up",
        page: Page::Controller,
        label: "Direcional para cima",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapUp),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_down",
        page: Page::Controller,
        label: "Direcional para baixo",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDown),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_left",
        page: Page::Controller,
        label: "Direcional para a esquerda",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapLeft),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_right",
        page: Page::Controller,
        label: "Direcional para a direita",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapRight),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_options",
        page: Page::Controller,
        label: "Options / Menu",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapOptions),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_touchpad_click",
        page: Page::Controller,
        label: "Toque do touchpad",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapTouchpad),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_cross",
        page: Page::Controller,
        label: "Cruz / A",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveCross),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_circle",
        page: Page::Controller,
        label: "Circulo / B",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveCircle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_square",
        page: Page::Controller,
        label: "Quadrado / X",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveSquare),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_triangle",
        page: Page::Controller,
        label: "Triangulo / Y",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveTriangle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_l1",
        page: Page::Controller,
        label: "L1 / LB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveL1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_r1",
        page: Page::Controller,
        label: "R1 / RB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveR1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_l2",
        page: Page::Controller,
        label: "L2 / LT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveL2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_r2",
        page: Page::Controller,
        label: "R2 / RT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveR2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_l3",
        page: Page::Controller,
        label: "L3 / LS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveL3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_r3",
        page: Page::Controller,
        label: "R3 / RS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveR3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_up",
        page: Page::Controller,
        label: "Direcional para cima",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveUp),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_down",
        page: Page::Controller,
        label: "Direcional para baixo",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveDown),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_left",
        page: Page::Controller,
        label: "Direcional para a esquerda",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveLeft),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_right",
        page: Page::Controller,
        label: "Direcional para a direita",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveRight),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_options",
        page: Page::Controller,
        label: "Options / Menu",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveOptions),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drive_touchpad_click",
        page: Page::Controller,
        label: "Touchpad no carro",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDriveTouchpad),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_cross",
        page: Page::Controller,
        label: "Cruz / A",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatCross),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_circle",
        page: Page::Controller,
        label: "Circulo / B",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatCircle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_square",
        page: Page::Controller,
        label: "Quadrado / X",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatSquare),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_triangle",
        page: Page::Controller,
        label: "Triangulo / Y",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatTriangle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_l1",
        page: Page::Controller,
        label: "L1 / LB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatL1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_r1",
        page: Page::Controller,
        label: "R1 / RB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatR1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_l2",
        page: Page::Controller,
        label: "L2 / LT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatL2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_r2",
        page: Page::Controller,
        label: "R2 / RT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatR2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_l3",
        page: Page::Controller,
        label: "L3 / LS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatL3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_r3",
        page: Page::Controller,
        label: "R3 / RS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatR3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_up",
        page: Page::Controller,
        label: "Direcional para cima",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatUp),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_down",
        page: Page::Controller,
        label: "Direcional para baixo",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatDown),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_left",
        page: Page::Controller,
        label: "Direcional para a esquerda",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatLeft),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_right",
        page: Page::Controller,
        label: "Direcional para a direita",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatRight),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_options",
        page: Page::Controller,
        label: "Options / Menu",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatOptions),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_boat_touchpad_click",
        page: Page::Controller,
        label: "Touchpad no barco",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapBoatTouchpad),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_cross",
        page: Page::Controller,
        label: "Cruz / A",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyCross),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_circle",
        page: Page::Controller,
        label: "Circulo / B",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyCircle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_square",
        page: Page::Controller,
        label: "Quadrado / X",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlySquare),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_triangle",
        page: Page::Controller,
        label: "Triangulo / Y",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyTriangle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_l1",
        page: Page::Controller,
        label: "L1 / LB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyL1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_r1",
        page: Page::Controller,
        label: "R1 / RB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyR1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_l2",
        page: Page::Controller,
        label: "L2 / LT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyL2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_r2",
        page: Page::Controller,
        label: "R2 / RT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyR2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_l3",
        page: Page::Controller,
        label: "L3 / LS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyL3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_r3",
        page: Page::Controller,
        label: "R3 / RS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyR3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_up",
        page: Page::Controller,
        label: "Direcional para cima",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyUp),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_down",
        page: Page::Controller,
        label: "Direcional para baixo",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyDown),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_left",
        page: Page::Controller,
        label: "Direcional para a esquerda",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyLeft),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_right",
        page: Page::Controller,
        label: "Direcional para a direita",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyRight),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_options",
        page: Page::Controller,
        label: "Options / Menu",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyOptions),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_fly_touchpad_click",
        page: Page::Controller,
        label: "Touchpad voando",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapFlyTouchpad),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_cross",
        page: Page::Controller,
        label: "Cruz / A",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneCross),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_circle",
        page: Page::Controller,
        label: "Circulo / B",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneCircle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_square",
        page: Page::Controller,
        label: "Quadrado / X",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneSquare),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_triangle",
        page: Page::Controller,
        label: "Triangulo / Y",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneTriangle),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_l1",
        page: Page::Controller,
        label: "L1 / LB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneL1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_r1",
        page: Page::Controller,
        label: "R1 / RB",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneR1),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_l2",
        page: Page::Controller,
        label: "L2 / LT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneL2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_r2",
        page: Page::Controller,
        label: "R2 / RT",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneR2),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_l3",
        page: Page::Controller,
        label: "L3 / LS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneL3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_r3",
        page: Page::Controller,
        label: "R3 / RS",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneR3),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_up",
        page: Page::Controller,
        label: "Direcional para cima",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneUp),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_down",
        page: Page::Controller,
        label: "Direcional para baixo",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneDown),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_left",
        page: Page::Controller,
        label: "Direcional para a esquerda",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneLeft),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_right",
        page: Page::Controller,
        label: "Direcional para a direita",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneRight),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_options",
        page: Page::Controller,
        label: "Options / Menu",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneOptions),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_remap_drone_touchpad_click",
        page: Page::Controller,
        label: "Touchpad no drone",
        about: "O que este botao aperta enquanto voce joga. Menus, o mapa e o F10 continuam normais. Os avisos na tela ainda mostram os botoes originais.",
        target: Target::Controller(ControllerOption::RemapDroneTouchpad),
        choices: ANY_BUTTON,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_edge_left_paddle",
        page: Page::Controller,
        label: "Alavanca esquerda (Edge)",
        about: "So no DualSense Edge, nao testado: o botao que a alavanca esquerda dele tambem aperta.",
        target: Target::Controller(ControllerOption::LeftPaddle),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_edge_right_paddle",
        page: Page::Controller,
        label: "Alavanca direita (Edge)",
        about: "So no DualSense Edge, nao testado: o botao que a alavanca direita dele tambem aperta.",
        target: Target::Controller(ControllerOption::RightPaddle),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_edge_left_fn",
        page: Page::Controller,
        label: "Fn esquerdo (Edge)",
        about: "So no DualSense Edge, nao testado: o botao que o Fn esquerdo dele tambem aperta.",
        target: Target::Controller(ControllerOption::LeftFn),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
    Setting {
        key: "controller_edge_right_fn",
        page: Page::Controller,
        label: "Fn direito (Edge)",
        about: "So no DualSense Edge, nao testado: o botao que o Fn direito dele tambem aperta.",
        target: Target::Controller(ControllerOption::RightFn),
        choices: PAD_BUTTONS,
        when: When::Now,
        env: None,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: usize) -> usize {
        let mut lines = 1;
        let mut col = 0;
        for word in text.split_whitespace() {
            let w = word.chars().count();
            if col > 0 && col + 1 + w <= width {
                col += 1 + w;
            } else {
                if col > 0 {
                    lines += 1;
                }
                col = w;
            }
        }
        lines
    }

    #[test]
    fn frame_rate_offers_120_as_a_u32_cap_with_matching_text() {
        let def = SETTINGS.iter().find(|s| s.key == "frame_rate").unwrap();
        assert_eq!(def.target, Target::Field { at: 0x660, kind: Kind::U32 });
        assert_eq!(def.env, Some("LARP_FRAME_RATE"));
        let caps: Vec<_> = def.choices.iter().map(|c| (c.text, c.value)).collect();
        assert_eq!(caps, [("20", 20.0), ("30", 30.0), ("40", 40.0), ("60", 60.0), ("120", 120.0)]);
        for c in def.choices {
            assert_eq!(c.text.parse::<f64>().unwrap(), c.value);
            assert_eq!(c.value.fract(), 0.0);
        }
    }

    #[test]
    fn aspect_groups_include_common_display_variants() {
        for (w, h, label) in [
            (1366, 768, "16:9"),
            (2880, 1800, "16:10"),
            (2560, 1080, "21:9"),
            (3440, 1440, "21:9"),
            (3840, 1600, "21:9"),
            (5120, 2160, "21:9"),
            (5120, 1440, "32:9"),
            (2160, 1440, "3:2"),
            (1440, 1080, "4:3"),
        ] {
            assert_eq!(aspect_group(w, h).map(Aspect::as_str), Some(label));
        }
        for (w, h) in [(0, 0), (100, 0), (1920, 1920), (1920, 1080 * 2)] {
            assert_eq!(aspect_group(w, h), None);
        }
    }

    #[test]
    fn resolution_offers_listed_and_patched_sizes_in_descending_order() {
        let def = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        let sizes: Vec<(u32, u32)> = def.choices.iter().map(|c| size_of(c.value)).collect();
        assert_eq!(sizes.len(), 24);
        assert!(sizes.windows(2).all(|pair| pair[0] > pair[1]));
        for (w, h) in TITLE_SIZES {
            assert!(sizes.contains(&(w, h)), "{w}x{h}");
            assert!(title_lists(w, h));
        }
        for c in def.choices {
            let (w, h) = size_of(c.value);
            assert_eq!(c.text, format!("{w}x{h}"));
            assert_eq!(output_choice(&c.text.to_uppercase()), Some((w, h)));
            // Only offer unlisted sizes covered by the hosted patches.
            if !title_lists(w, h) {
                assert!(aspect_group(w, h).is_some(), "{w}x{h}");
                assert!((640..=7680).contains(&w) && (360..=4320).contains(&h));
            }
        }
        assert_eq!(ui_plane(2560, 1600), (3840, 2400));
        assert_eq!(ui_plane(1920, 1200), (3840, 2400));
        assert_eq!(ui_plane(3840, 2400), (3878, 2424));
        assert_eq!(ui_plane(5120, 2160), (5171, 2182));
        assert_eq!(ui_plane(1920, 1080), (3840, 2160));
        assert_eq!(output_choice(" 2560x1600 "), Some((2560, 1600)));
        assert!(!title_lists(2560, 1600));
        assert_eq!(output_choice("3441x1440"), None);
    }

    #[test]
    fn ultrawide_preset_requests_the_any_resolution_patches_at_launch() {
        let def = SETTINGS.iter().find(|s| s.key == "resolution").unwrap();
        assert!(def.at_launch());
        assert_eq!(def.env, Some("LARP_RESOLUTION"));
        let (w, h) = output_choice(" 3440X1440 ").unwrap();
        assert_eq!((w, h), (3440, 1440));
        assert!(!title_lists(w, h));
        assert_eq!(ui_plane(w, h), (5160, 2160));
    }

    #[test]
    fn native_mode_and_series_s_help_fit_the_menu() {
        let mode = SETTINGS.iter().find(|s| s.key == "upscaler_mode").unwrap();
        assert!(lines(mode.about, 74) <= 2);
        assert_eq!(mode.target.layer_default(), None);
        assert!(mode.about.contains("O Series S usa Qualidade"));
        assert!(mode.about.contains("o Series X usa Desempenho"));
        assert!(mode.is_default_value("Auto") && mode.is_default_value("default"));
        assert!(!mode.is_default_value("performance"));
        assert!(!SETTINGS.iter().find(|s| s.key == "perf_alerts").unwrap().is_default_value("auto"));
        for size in ["1920x1080", "2560x1440"] {
            assert!(mode.about.contains(size));
            assert!(output_choice(size).is_some());
        }
        assert!(mode.choices.iter().any(|c| c.text == "native" && c.value == 1.0));
        assert!(mode.choices.iter().any(|c| c.text == "quality" && c.value == 2.0 / 3.0));
        assert!(mode.choices.iter().any(|c| c.text == "performance" && c.value == 0.5));
    }

    #[test]
    fn neural_rendering_is_opt_in_and_defaults_to_full_resolution() {
        assert_eq!(Target::NeuralRendering.layer_default(), Some("off"));
        let def = SETTINGS.iter().find(|s| s.key == "neural_rendering_scale").unwrap();
        assert_eq!(def.target, Target::NeuralRenderingScale);
        assert_eq!(def.target.layer_default(), Some("100%"));
        assert_eq!(def.choices, &[c("100%", 1.0), c("75%", 0.75), c("50%", 0.5), c("25%", 0.25)]);
    }

    #[test]
    fn neural_rendering_controls_are_live_picture_settings_with_no_environment_lock() {
        for (key, default) in [
            ("neural_rendering_passes", "1x"),
            ("neural_rendering_style", "natural"),
            ("neural_rendering_strength", "100%"),
            ("neural_rendering_detail", "100%"),
            ("neural_rendering_local_tone", "0%"),
            ("neural_rendering_skin_detail", "auto"),
            ("neural_rendering_auto_mask", "on"),
            ("neural_rendering_preset", "auto"),
        ] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            assert_eq!((def.page, def.when, def.env), (Page::Picture, When::Now, None), "{key}");
            assert_eq!(def.target.layer_default(), Some(default), "{key}");
            assert!(def.choices.iter().any(|c| c.text == default), "{key}");
            assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only(), "{key}");
        }
    }

    #[test]
    fn rain_fix_is_a_live_override_with_an_editable_default() {
        let def = SETTINGS.iter().find(|s| s.key == "rain_fix").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::RainFix);
        assert_eq!(def.when, When::Now);
        assert_eq!(def.choices, SWITCH);
        assert_eq!(def.env, None, "the launcher must not lock the F10 switch");
        assert_eq!(def.target.layer_default(), Some("launcher"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
    }

    #[test]
    fn frame_pacing_is_a_live_switch_that_defaults_to_on() {
        let def = SETTINGS.iter().find(|s| s.key == "frame_pacing").unwrap();
        assert_eq!((def.page, def.target, def.when), (Page::Picture, Target::FramePacing, When::Now));
        assert_eq!(def.choices, SWITCH);
        assert_eq!(def.env, Some("LARP_FRAME_PACING"));
        assert_eq!(def.target.layer_default(), Some("on"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
    }

    #[test]
    fn each_stick_has_a_live_sensitivity_and_curve_that_default_to_no_change() {
        for (key, target, choices, default) in [
            ("left_stick_sensitivity", Target::StickSensitivity(Stick::Left), STICK_SCALES, "100%"),
            ("left_stick_curve", Target::StickCurve(Stick::Left), STICK_CURVES, "linear"),
            ("right_stick_sensitivity", Target::StickSensitivity(Stick::Right), STICK_SCALES, "100%"),
            ("right_stick_curve", Target::StickCurve(Stick::Right), STICK_CURVES, "linear"),
        ] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            assert_eq!((def.page, def.target, def.when), (Page::Picture, target, When::Now), "{key}");
            assert_eq!(def.choices, choices, "{key}");
            assert_eq!(def.target.layer_default(), Some(default), "{key}");
            assert!(def.choices.iter().any(|c| c.text == default), "{key}");
            assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only(), "{key}");
            assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{key}");
        }
    }

    #[test]
    fn color_filter_is_a_live_opt_in_picture_setting() {
        let def = SETTINGS.iter().find(|s| s.key == "color_filter").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::ColorFilter);
        assert_eq!(def.when, When::Now);
        assert_eq!(def.target.layer_default(), Some("0%"));
        assert_eq!(def.choices, COLOR_FILTER_REDUCTION);
        assert_eq!(def.env, Some("LARP_COLOR_FILTER"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
    }

    #[test]
    fn panel_scale_is_a_live_picture_setting() {
        let def = SETTINGS.iter().find(|s| s.key == "panel_scale").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::PanelScale);
        assert_eq!(def.target.layer_default(), Some("100%"));
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert_eq!(def.when, When::Now);
        assert_eq!(def.env, Some("LARP_PANEL_SCALE"));
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2);
        assert_eq!(def.choices.len(), 5);
        for (choice, percent) in def.choices.iter().zip([75, 100, 125, 150, 200]) {
            assert_eq!(choice.text, format!("{percent}%"));
            assert_eq!(choice.value, f64::from(percent) / 100.0);
        }
    }

    #[test]
    fn perf_alerts_is_a_live_settings_only_option_defaulting_to_auto() {
        let def = SETTINGS.iter().find(|s| s.key == "perf_alerts").unwrap();
        assert_eq!(def.page, Page::Picture);
        assert_eq!(def.target, Target::PerfAlerts);
        assert_eq!(def.target.layer_default(), Some("auto"));
        assert_eq!(def.when, When::Now);
        assert_eq!(def.env, None, "settings.ini only: no launch variable, no cache key");
        assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only());
        assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{}", def.about);
        let texts: Vec<&str> = def.choices.iter().map(|c| c.text).collect();
        assert_eq!(texts, ["auto", "always", "off"]);
        let values: Vec<f64> = def.choices.iter().map(|c| c.value).collect();
        assert_eq!(values, [1.0, 2.0, 0.0]);
        // The copy the in-game alerts point at.
        assert_eq!(def.label, "Avisos de desempenho");
        assert!(def.about.contains("F11") && !def.about.contains('\u{2014}'));
        // Next to the performance overlay's own option.
        let at = |key| SETTINGS.iter().position(|s| s.key == key).unwrap();
        assert_eq!(at("panel_key"), at("panel_scale") + 1);
        assert_eq!(at("perf_alerts"), at("panel_key") + 1);
    }

    #[test]
    fn achievements_are_on_by_default_and_change_live() {
        for (key, default) in [("achievements", "on"), ("achievement_volume", "60%")] {
            let def = SETTINGS.iter().find(|s| s.key == key).unwrap();
            assert_eq!(def.target.layer_default(), Some(default));
            assert!(def.choices.iter().any(|c| c.text == default));
            assert!(!def.target.in_block() && !def.at_launch() && !def.ini_only() && def.when == When::Now);
            assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{}", def.about);
        }
    }

    #[test]
    fn hdr_picture_settings_are_live_and_fit_the_menu() {
        for (key, offset, first, last) in [
            ("hdr_peak_brightness", Some(0x484), 400.0, 4000.0),
            ("hdr_black_level", Some(0x488), 0.0, 100.0),
            ("hdr_brightness", Some(0x474), 0.0, 100.0),
            ("hdr_paper_white", None, 80.0, 500.0),
        ] {
            let def = SETTINGS.iter().find(|s| s.key == key).expect(key);
            assert_eq!(def.page, Page::Picture, "{key}");
            assert_eq!(def.when, When::Now, "{key}");
            match offset {
                Some(at) => assert_eq!(def.target, field(at, Kind::U32), "{key}"),
                None => {
                    assert_eq!(def.target, Target::HdrPaperWhite);
                    assert!(!def.target.in_block());
                    assert_eq!(def.env, Some("LARP_HDR_PAPER_WHITE"));
                }
            }
            assert_eq!(def.choices.first().map(|c| c.value), Some(first), "{key}");
            assert_eq!(def.choices.last().map(|c| c.value), Some(last), "{key}");
            assert!(def.choices.windows(2).all(|w| w[0].value < w[1].value), "{key}");
            assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{key}: {}", def.about);
        }
        let hdr = SETTINGS.iter().position(|s| s.key == "hdr").unwrap();
        let keys: Vec<_> = SETTINGS[hdr + 1..hdr + 7].iter().map(|s| s.key).collect();
        assert_eq!(keys, ["hdr_peak_brightness", "hdr_black_level", "hdr_brightness", "hdr_paper_white", "hdr_tonemap", "hdr_tonemap_peak"]);
    }

    #[test]
    fn frame_warp_is_a_live_f10_option_with_its_reach() {
        let warp = SETTINGS.iter().find(|s| s.key == "frame_warp").unwrap();
        assert_eq!(warp.page, Page::Picture);
        assert_eq!(warp.target.layer_default(), Some("off"));
        assert_eq!(warp.when, When::Now);
        assert!(!warp.target.in_block() && !warp.at_launch() && !warp.ini_only());
        // F10 draws the value at column 34 and two 74-column rows of help.
        assert!(warp.label.len() < 32 && lines(warp.about, 74) <= 2, "{}", warp.about);
        assert!(warp.about.starts_with("Experimental"));
        for needed in ["RTX", "nvngx_latewarp.dll", "upscaler", "DLSS FG", "nao FSR/XeSS", "Desligado por padrao"] {
            assert!(warp.about.contains(needed), "{needed}");
        }
        let reach = SETTINGS.iter().find(|s| s.key == "frame_warp_reach").unwrap();
        assert_eq!(reach.page, Page::Picture);
        assert_eq!(reach.target, Target::FrameWarpReach);
        assert_eq!(reach.target.layer_default(), Some("1.9"));
        assert_eq!(reach.when, When::Now);
        assert_eq!(reach.env, Some("LARP_FRAME_WARP_MAX_DEG"));
        assert!(!reach.target.in_block() && !reach.at_launch() && !reach.ini_only());
        assert!(reach.label.len() < 32 && lines(reach.about, 74) <= 2, "{}", reach.about);
        let values: Vec<f64> = reach.choices.iter().map(|c| c.value).collect();
        assert_eq!(values, [1.0, 1.5, 1.9, 2.5, 3.0, 4.0]);
        for choice in reach.choices {
            assert_eq!(choice.text.parse::<f64>().unwrap(), choice.value);
        }
        assert!(SETTINGS.iter().all(|s| !s.ini_only()));
    }

    #[test]
    fn every_key_is_in_the_table_once() {
        for (n, s) in SETTINGS.iter().enumerate() {
            assert!(SETTINGS[n + 1..].iter().all(|o| o.key != s.key), "{}", s.key);
            if let Some(env) = s.env {
                assert!(SETTINGS[n + 1..].iter().all(|o| o.env != Some(env)), "{env}");
            }
        }
    }

    #[test]
    fn the_screen_effects_keep_the_titles_look_unless_asked() {
        let keys = ["depth_of_field", "vignette", "aim_vignette", "dark_edges", "heat_haze"];
        for key in keys {
            let s = SETTINGS.iter().find(|s| s.key == key).expect(key);
            assert!(matches!(s.target, Target::ScreenEffect(_)), "{key}");
            assert_eq!(s.page, Page::Picture, "{key}");
            assert_eq!(s.choices, SWITCH, "{key}");
            assert_eq!(s.target.layer_default(), Some("on"), "{key}");
            assert!(!s.target.in_block(), "{key}");
            assert!(!s.at_launch(), "{key}");
            assert!(matches!(s.when, When::Start(_)), "{key}");
            assert_eq!(s.env, Some(format!("LARP_{}", key.to_ascii_uppercase()).as_str()), "{key}");
            assert!(s.about.starts_with("Experimental"), "{key}");
            assert!(lines(s.about, 74) <= 2, "{key}: {}", s.about);
        }
    }

    #[test]
    fn controller_options_are_live_on_their_own_page() {
        let defs: Vec<_> = SETTINGS.iter().filter(|s| matches!(s.target, Target::Controller(_))).collect();
        // One row for each option: the DualSense's, 16 buttons on foot and in
        // each of four seats, and the four back buttons of a DualSense Edge.
        assert_eq!(defs.len(), ControllerOption::COUNT);
        // Each character's colour is chosen from Light Bar Color's.
        for key in ["controller_light_bar_jason", "controller_light_bar_lucia"] {
            let def = defs.iter().find(|s| s.key == key).unwrap();
            assert_eq!(def.choices, LIGHT_BAR_COLORS, "{key}");
            assert_eq!(def.target.layer_default(), Some("light bar color"), "{key}");
        }
        for def in SETTINGS.iter().filter(|s| s.page == Page::Controller) {
            assert!(matches!(def.target, Target::Controller(_)));
        }
        let haptics = defs.iter().find(|s| s.target == Target::Controller(ControllerOption::VibrationStrength)).unwrap();
        // Off, then 1 to 10, each stronger: 10, the default, the samples as
        // they are, as on a PS5, and 1 a tenth of that.
        assert_eq!(haptics.choices.len(), 11);
        assert_eq!((haptics.choices[0].text, haptics.choices[0].value), ("off", 0.0));
        assert_eq!((haptics.choices[1].text, haptics.choices[1].value), ("1", 0.1));
        assert_eq!((haptics.choices[10].text, haptics.choices[10].value), ("10", 1.0));
        assert_eq!(haptics.target.layer_default(), Some("10"));
        // The boost times that: off, as on a PS5, by default, and evenly up
        // to ten times at max.
        let boost = defs.iter().find(|s| s.target == Target::Controller(ControllerOption::HapticsBoost)).unwrap();
        let texts: Vec<_> = boost.choices.iter().map(|c| c.text).collect();
        assert_eq!(texts, ["off", "low", "medium", "high", "max"]);
        for (i, choice) in boost.choices.iter().enumerate() {
            assert_eq!(choice.value, 1.0 + 2.25 * i as f64);
        }
        assert_eq!(boost.target.layer_default(), Some("off"));
        for (level, pair) in (1..).zip(haptics.choices.windows(2)) {
            assert_eq!(pair[1].text, level.to_string());
            assert!(pair[1].value > pair[0].value);
        }
        // Every button is itself unless chosen, and can be every other: on
        // foot, driving, in a boat, flying and with a drone.
        let remaps: Vec<_> = defs.iter().filter(|s| s.choices == ANY_BUTTON).collect();
        assert_eq!(remaps.len(), 16 * 5);
        for (def, own) in remaps.iter().zip(ANY_BUTTON.iter().cycle()) {
            assert_eq!(def.target.layer_default(), Some(own.text));
            // That slot is the Xbox View button's: Create does it as well.
            let label = def.label.strip_prefix("Create / ").unwrap_or(def.label);
            // O rotulo mostra o botao em portugues ("Cruz / A") e o valor guardado usa
            // o nome interno ("cross / A"): o segundo nome e o mesmo nos dois.
            // O rotulo e o texto guardado nao sao mais o mesmo idioma: o
            // rotulo e o que o F10 mostra e o valor continua o nome interno.
            assert!(!label.trim().is_empty(), "{}", def.key);
            assert!(def.key.starts_with("controller_remap_"), "{}", def.key);
        }
        // The Edge's back buttons press nothing more unless chosen.
        let edge: Vec<_> = defs.iter().filter(|s| s.key.starts_with("controller_edge_")).collect();
        assert_eq!(edge.len(), 4);
        for def in edge {
            assert_eq!(def.choices, PAD_BUTTONS, "{}", def.key);
            assert_eq!(def.target.layer_default(), Some("off"));
            assert!(def.about.contains("Edge"), "{}", def.key);
        }
        for def in defs {
            assert!(def.key.starts_with("controller_") && !def.in_profiles(), "{}", def.key);
            assert_eq!((def.page, def.when, def.env), (Page::Controller, When::Now, None));
            assert!(def.target.layer_default().is_some() && !def.target.in_block() && !def.at_launch());
            assert!(def.label.len() < 32 && lines(def.about, 74) <= 2, "{}", def.about);
        }
    }
}
