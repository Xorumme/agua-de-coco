//! The model on a compute queue of its own (on by default; `LARP_DLSS_NR_ASYNC=0` turns it off).
//!
//! On the graphics queue the model holds the next frame's draws back for as long as it runs. Here the
//! graphics queue only makes the proxy and keeps a copy of the picture, and the model runs beside the next
//! frame's draws. The window has a queue of its own (`crate::present_queue`): a list there waits for the
//! model alone, lays its change on the kept picture and is presented at once ([`send`], [`lay`]). Where the
//! present reads the frame back or lays planes on it, the model runs on the graphics queue as without this.
//!
//! Order: a place's list on the graphics queue signals `State::fence`, the model's list waits for it and
//! signals [`Ahead::fence`], and the window's list waits for that and signals [`Ahead::laid`]. The graphics
//! queue waits for both before it writes the place again, so what a frame named can be let go by
//! `State::fence` alone two presents later.

use super::*;

pub(super) fn asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| !std::env::var("LARP_DLSS_NR_ASYNC").is_ok_and(|v| v.trim() == "0"))
}

/// One frame's textures. Two are enough: a present waits for the lists of the one two before it.
struct Place {
    picture: ID3D12Resource,
    proxy: ID3D12Resource,
    model: ID3D12Resource,
    /// [`Ahead::fence`]'s value behind the model's last run on it.
    run: u64,
    /// [`Ahead::laid`]'s value behind the last list that laid it on the window's buffer.
    read: u64,
    /// What the model's last run names, where [`send`] ran it: let go when the place is taken again.
    hold: Option<Box<dyn Any + Send>>,
}

/// A frame the model was given, to be laid on a buffer of the window by [`lay`].
pub(crate) struct Beside {
    place: usize,
    made: Made,
    constants: Constants,
    slot: u32,
}

pub(super) struct Ahead {
    queue: ID3D12CommandQueue,
    fence: ID3D12Fence,
    sent: u64,
    lists: Vec<OwnList>,
    places: Vec<Place>,
    next: usize,
    /// Signalled on the window's own queue behind each list of `laid_lists`.
    laid: ID3D12Fence,
    laid_sent: u64,
    laid_lists: Vec<OwnList>,
    /// The queue that signalled `laid` last: the window's own, or frame generation's ([`before`]).
    laid_on: usize,
    /// The picture as shown, named only by lists on the queue of `laid_on`.
    shown: Option<ID3D12Resource>,
}

impl Ahead {
    fn new(device: &ID3D12Device) -> windows::core::Result<Ahead> {
        // SAFETY: plain object creation.
        unsafe {
            Ok(Ahead {
                queue: device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                    Type: D3D12_COMMAND_LIST_TYPE_COMPUTE,
                    ..Default::default()
                })?,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                sent: 0,
                lists: Vec::new(),
                places: Vec::new(),
                next: 0,
                laid: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                laid_sent: 0,
                laid_lists: Vec::new(),
                laid_on: 0,
                shown: None,
            })
        }
    }

    /// A closed list of ours whose last run has finished, or a new one.
    fn list(&mut self, device: &ID3D12Device) -> windows::core::Result<usize> {
        // SAFETY: our fence; plain object creation.
        unsafe {
            let finished = self.fence.GetCompletedValue();
            if let Some(at) = self.lists.iter().position(|l| l.sent <= finished) {
                return Ok(at);
            }
            let kind = D3D12_COMMAND_LIST_TYPE_COMPUTE;
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, kind, &allocator, None)?;
            list.Close()?;
            self.lists.push(OwnList { allocator, list, sent: 0 });
        }
        Ok(self.lists.len() - 1)
    }

    /// Runs what `record` records behind `value` of `behind`. False: nothing of it runs.
    fn run(
        &mut self,
        device: &ID3D12Device,
        (behind, value): (&ID3D12Fence, u64),
        record: impl FnOnce(&ID3D12GraphicsCommandList) -> bool,
    ) -> windows::core::Result<bool> {
        let at = self.list(device)?;
        let own = &mut self.lists[at];
        // SAFETY: the list's last run has finished; the fences and the queue are ours.
        unsafe {
            own.allocator.Reset()?;
            own.list.Reset(&own.allocator, None)?;
            let good = record(&own.list);
            own.list.Close()?;
            if !good {
                return Ok(false);
            }
            let list: ID3D12CommandList = own.list.cast()?;
            self.queue.Wait(behind, value)?;
            crate::residency::execute(&self.queue, &[Some(list)])?;
            self.sent += 1;
            own.sent = self.sent;
            self.queue.Signal(&self.fence, self.sent)?;
        }
        Ok(true)
    }
}

/// Lets go of the frames the model was given: an empty list of ours goes behind
/// the model's last run and the last list on the window's queue, so that `State::fence` says when everything
/// they name is free.
pub(super) fn settle(host: &Host, s: &mut State) {
    let Some(ahead) = s.ahead.as_mut() else { return };
    let holds: Vec<Box<dyn Any + Send>> = ahead.places.iter_mut().filter_map(|p| p.hold.take()).collect();
    if holds.is_empty() {
        return;
    }
    let behind = follow(host, ahead, ahead.sent, ahead.laid_sent);
    if behind && s.run(host, |_| ()) {
        s.retire(Box::new(holds));
    } else {
        std::mem::forget(holds);
        give_up("the model's own queue could not be followed".to_owned());
    }
}

/// Puts the graphics queue behind `run` of the model's fence and `read` of the window's.
fn follow(host: &Host, ahead: &Ahead, run: u64, read: u64) -> bool {
    // SAFETY: our fences, at values that were signalled.
    host.with_queue(crate::queues::GRAPHICS, |q| unsafe {
        if run != 0 {
            q.Wait(&ahead.fence, run)?;
        }
        if read != 0 {
            q.Wait(&ahead.laid, read)?;
        }
        Ok::<_, windows::core::Error>(())
    })
    .is_ok()
}

/// The textures of both places go with the rest of what was made ([`State::retire_made`]).
pub(super) fn retire_places(s: &mut State) {
    let Some(ahead) = s.ahead.as_mut() else { return };
    let places = std::mem::take(&mut ahead.places);
    let shown = ahead.shown.take();
    if !places.is_empty() || shown.is_some() {
        s.retire(Box::new((places.into_iter().map(|p| (p.picture, p.proxy, p.model)).collect::<Vec<_>>(), shown)));
    }
}

/// The queue and the textures, made where they are not there yet.
fn ready(host: &Host, s: &mut State, shown: &HostTexture, made: Made) -> Result<(), String> {
    if s.ahead.is_none() {
        s.ahead = Some(Ahead::new(&host.device).map_err(|e| format!("no queue of its own ({e})"))?);
        tracing::info!("neural rendering (picture stage): the model runs on a compute queue of its own (LARP_DLSS_NR_ASYNC)");
    }
    // SAFETY: a live resource.
    let format = unsafe { shown.texture.GetDesc() }.Format;
    let ahead = s.ahead.as_mut().ok_or("no queue of its own")?;
    while ahead.places.len() < 2 {
        ahead.places.push(Place {
            picture: texture(host, made.size, format, PROXY_REST)?,
            proxy: texture(host, made.work, proxy_format(), PROXY_REST)?,
            model: texture(host, made.work, proxy_format(), OUTPUT_REST)?,
            run: 0,
            read: 0,
            hold: None,
        });
    }
    Ok(())
}

/// Keeps the title's picture in `picture` and makes the model's `proxy` of it.
///
/// # Safety
/// `list` is an open list of ours for the graphics queue; the textures are at rest there.
#[allow(clippy::too_many_arguments)]
unsafe fn keep(
    list: &ID3D12GraphicsCommandList,
    pass: &Pass,
    slot: u32,
    shown: &HostTexture,
    (picture, proxy): (&ID3D12Resource, &ID3D12Resource),
    made: Made,
    constants: &Constants,
) {
    let (read, unread) = crate::barriers::bracket(shown, crate::barriers::ACCESS_COPY_SOURCE);
    // SAFETY: the caller's; the title's picture is bracketed to where a copy reads it.
    unsafe {
        crate::barriers::record_textures(list, &read);
        list.ResourceBarrier(&[transition(picture, PROXY_REST, D3D12_RESOURCE_STATE_COPY_DEST)]);
        list.CopyResource(picture, &shown.texture);
        list.ResourceBarrier(&[
            transition(picture, D3D12_RESOURCE_STATE_COPY_DEST, PROXY_REST),
            transition(proxy, PROXY_REST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
        ]);
        crate::barriers::record_textures(list, &unread);
        pass.dispatch(list, slot, [Some((picture, made.picture.view)), None, None], (proxy, proxy_format()), constants, made.work);
        list.ResourceBarrier(&[transition(proxy, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, PROXY_REST)]);
    }
}

/// Runs the model on its own queue behind our last list on the graphics queue, and gives back what the run
/// names, to be held until it is over.
fn model(
    host: &Host,
    ngx: &crate::dlss::Ngx,
    s: &mut State,
    (proxy, output): (ID3D12Resource, ID3D12Resource),
    made: Made,
    inputs: crate::dlssfg::NeuralInputs,
    tuning: &Tuning,
) -> Result<Box<dyn Any + Send>, String> {
    let (handle, params, fresh) = s.feature.as_ref().map(|f| (f.handle, f.params, f.fresh)).ok_or("no feature")?;
    let reset = inputs.reset || fresh || s.gap;
    let behind = (s.fence.clone(), s.sent);
    let ahead = s.ahead.as_mut().ok_or("no queue of its own")?;
    let mut code = 0;
    let sent = ahead.run(&host.device, (&behind.0, behind.1), |list| {
        let map = Map { params: params as *mut Params, layout: ngx.layout };
        let _held = crate::dlss::lock();
        set_evaluation(&map, (&proxy, &output), &inputs, made.work, reset, tuning);
        // SAFETY: an open compute list of ours, a live feature and map, under NGX's lock.
        code = unsafe { (ngx.evaluate)(list.as_raw(), handle as *const c_void, map.params, std::ptr::null()) };
        succeeded(code)
    });
    match sent {
        Ok(true) => {}
        Ok(false) => return Err(format!("NGX refused an evaluation on a compute list ({})", crate::dlss::result_text(code))),
        Err(e) => {
            // It may run: what it names is never let go.
            std::mem::forget((inputs, proxy, output));
            return Err(format!("the model's list did not run ({e})"));
        }
    }
    if let Some(f) = s.feature.as_mut() {
        f.fresh = false;
    }
    s.gap = false;
    if EVALUATED.fetch_add(1, Relaxed) == 0 {
        tracing::info!(
            picture = format_args!("{}x{}", made.size[0], made.size[1]),
            model = format_args!("{}x{}", made.work[0], made.work[1]),
            ?tuning,
            "neural rendering (picture stage): the first frame was handed to the model's own queue"
        );
    }
    Ok(Box::new((inputs.hold, inputs.depth, inputs.vectors, proxy, output)))
}

/// Hands this frame to the model, to be laid on the window's buffer by [`lay`] on the window's own queue.
#[allow(clippy::too_many_arguments)]
pub(super) fn send(
    host: &Host,
    ngx: &crate::dlss::Ngx,
    s: &mut State,
    shown: &HostTexture,
    made: Made,
    inputs: crate::dlssfg::NeuralInputs,
    constants: Constants,
    tuning: &Tuning,
) -> Result<Beside, String> {
    ready(host, s, shown, made)?;
    let ahead = s.ahead.as_mut().ok_or("no queue of its own")?;
    if ahead.shown.is_none() {
        ahead.shown = Some(texture(host, made.size, made.picture.store, D3D12_RESOURCE_STATE_COMMON)?);
        tracing::info!("neural rendering (picture stage): shown from the window's own queue");
    }
    let at = ahead.next;
    ahead.next = (at + 1) % ahead.places.len();
    let (run, read) = (ahead.places[at].run, ahead.places[at].read);
    let earlier = ahead.places[at].hold.take();
    if !follow(host, ahead, run, read) {
        std::mem::forget(earlier);
        return Err("the graphics queue did not wait for the model".to_owned());
    }
    let place = &ahead.places[at];
    let (picture, proxy, output) = (place.picture.clone(), place.proxy.clone(), place.model.clone());
    let pass = s.pass.clone();
    let slot = ((s.sent + 1) % u64::from(VIEW_RING)) as u32 * VIEWS_PER_FRAME;
    // SAFETY: an open list of ours; the place's textures are at rest behind what was followed above.
    let ran = s.run(host, |list| unsafe { keep(list, &pass, slot, shown, (&picture, &proxy), made, &constants) });
    if !ran {
        std::mem::forget(earlier);
        return Err("a list on the graphics queue did not run".to_owned());
    }
    s.retire(Box::new((earlier, Held(Some(shown.texture.clone())))));
    let hold = model(host, ngx, s, (proxy, output), made, inputs, tuning)?;
    let ahead = s.ahead.as_mut().ok_or("no queue of its own")?;
    ahead.places[at].run = ahead.sent;
    ahead.places[at].hold = Some(hold);
    Ok(Beside { place: at, made, constants, slot: slot + 4 })
}

/// The model's change laid on the kept picture, and that copied to `into` (a copy's destination before and
/// after).
///
/// # Safety
/// `list` is an open direct list of ours that runs behind the model's run of the place, on the queue of
/// [`Ahead::laid_on`]; the textures are the place's and [`Ahead::shown`], at rest.
unsafe fn change(
    list: &ID3D12GraphicsCommandList,
    pass: &Pass,
    frame: &Beside,
    slot: u32,
    [picture, proxy, model, shown]: [&ID3D12Resource; 4],
    into: &ID3D12Resource,
) {
    // SAFETY: the caller's.
    unsafe {
        list.ResourceBarrier(&[
            transition(model, OUTPUT_REST, PROXY_REST),
            transition(shown, D3D12_RESOURCE_STATE_COMMON, OUTPUT_REST),
        ]);
        pass.dispatch(
            list,
            slot,
            [Some((picture, frame.made.picture.view)), Some((proxy, proxy_format())), Some((model, proxy_format()))],
            (shown, frame.made.picture.store),
            &Constants { mode: 1, ..frame.constants },
            frame.made.size,
        );
        list.ResourceBarrier(&[
            transition(model, PROXY_REST, OUTPUT_REST),
            transition(shown, OUTPUT_REST, D3D12_RESOURCE_STATE_COPY_SOURCE),
        ]);
        list.CopyResource(into, shown);
        list.ResourceBarrier(&[transition(shown, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COMMON)]);
    }
}

/// Whether the model's change can be laid on `bare`, the title's colour without its interface, as on the picture.
fn fits(bare: &ID3D12Resource, made: Made) -> bool {
    // SAFETY: a live resource.
    let desc = unsafe { bare.GetDesc() };
    [desc.Width as u32, desc.Height] == made.size && desc.Format == made.picture.view && desc.Format == made.picture.store
}

/// The change laid on `bare` in place. Where the picture has no interface the two are the same to the bit; under the
/// interface the model's change is the one it made to the interface, which it mostly leaves alone.
///
/// # Safety
/// As [`change`]'s; `bare` was written on the graphics queue in front of the place's list, and rests in
/// [`crate::hudless::COPY_REST`].
unsafe fn change_bare(
    list: &ID3D12GraphicsCommandList,
    pass: &Pass,
    frame: &Beside,
    [proxy, model, shown]: [&ID3D12Resource; 3],
    bare: &ID3D12Resource,
) {
    use crate::hudless::COPY_REST;
    // SAFETY: the caller's. (`change` reads its picture before it writes `into`: the barriers between are its own
    // for all but `bare`, which goes from read to written here.)
    unsafe {
        list.ResourceBarrier(&[
            transition(bare, COPY_REST, PROXY_REST),
            transition(model, OUTPUT_REST, PROXY_REST),
            transition(shown, D3D12_RESOURCE_STATE_COMMON, OUTPUT_REST),
        ]);
        pass.dispatch(
            list,
            frame.slot + 4,
            [Some((bare, frame.made.picture.view)), Some((proxy, proxy_format())), Some((model, proxy_format()))],
            (shown, frame.made.picture.store),
            &Constants { mode: 1, ..frame.constants },
            frame.made.size,
        );
        list.ResourceBarrier(&[
            transition(bare, PROXY_REST, D3D12_RESOURCE_STATE_COPY_DEST),
            transition(model, PROXY_REST, OUTPUT_REST),
            transition(shown, OUTPUT_REST, D3D12_RESOURCE_STATE_COPY_SOURCE),
        ]);
        list.CopyResource(bare, shown);
        list.ResourceBarrier(&[
            transition(bare, D3D12_RESOURCE_STATE_COPY_DEST, COPY_REST),
            transition(shown, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COMMON),
        ]);
    }
}

/// `queue` signals `laid` from here on: behind what the queue before it did, so that the fence never goes
/// back and `shown` has one writer at a time.
fn take_turn(ahead: &mut Ahead, queue: &ID3D12CommandQueue) -> windows::core::Result<()> {
    let now = queue.as_raw() as usize;
    if ahead.laid_on != now {
        if ahead.laid_sent != 0 {
            // SAFETY: our fence, at a value that was signalled.
            unsafe { queue.Wait(&ahead.laid, ahead.laid_sent)? };
        }
        ahead.laid_on = now;
    }
    Ok(())
}

/// Records the frame as shown into `into`, for a list of frame generation's own queue ([`before`]).
///
/// # Safety
/// As [`change`]'s; `into` is a copy's destination.
pub(super) unsafe fn record(s: &State, list: &ID3D12GraphicsCommandList, frame: &Beside, into: &ID3D12Resource) -> bool {
    let Some(ahead) = s.ahead.as_ref() else { return false };
    let (Some(place), Some(shown)) = (ahead.places.get(frame.place), ahead.shown.as_ref()) else { return false };
    // SAFETY: the caller's.
    unsafe { change(list, &s.pass, frame, frame.slot, [&place.picture, &place.proxy, &place.model, shown], into) };
    true
}

/// Puts frame generation's own `queue` behind the model's run of `frame`, before the list [`record`] wrote to.
pub(super) fn before(s: &mut State, queue: &ID3D12CommandQueue, frame: &Beside) -> bool {
    let Some(ahead) = s.ahead.as_mut() else { return false };
    let Some(run) = ahead.places.get(frame.place).map(|p| p.run) else { return false };
    // SAFETY: our fence, at a value that was signalled.
    take_turn(ahead, queue).and_then(|()| unsafe { queue.Wait(&ahead.fence, run) }).is_ok()
}

/// Says on `queue` that the list [`record`] wrote to is over: the place can be written again behind it.
pub(super) fn after(s: &mut State, queue: &ID3D12CommandQueue, frame: &Beside) -> bool {
    let Some(ahead) = s.ahead.as_mut() else { return false };
    let value = ahead.laid_sent + 1;
    // SAFETY: our fence, on the queue whose turn it is.
    if let Err(e) = unsafe { queue.Signal(&ahead.laid, value) } {
        std::mem::forget((std::mem::take(&mut ahead.places), ahead.shown.take()));
        give_up(format!("frame generation's list could not be followed ({e})"));
        return false;
    }
    ahead.laid_sent = value;
    if let Some(place) = ahead.places.get_mut(frame.place) {
        place.read = value;
    }
    true
}

/// On the window's own queue, behind the model alone: its change laid on the kept picture, that copied to
/// `back` (at rest before and after), and what `over` records on it, given in the copy's state. `bare` has the
/// change laid on it too, and is held as long as the place.
pub(super) fn lay(
    host: &Host,
    queue: &ID3D12CommandQueue,
    s: &mut State,
    frame: &Beside,
    back: &ID3D12Resource,
    bare: Option<&Arc<ID3D12Resource>>,
    over: impl FnOnce(&ID3D12GraphicsCommandList, bool),
) -> crate::overlay::ingame::Sent {
    use crate::overlay::ingame::Sent;
    let pass = s.pass.clone();
    let Some(ahead) = s.ahead.as_mut() else { return Sent::NotSubmitted };
    let (Some(place), Some(shown)) = (ahead.places.get(frame.place), ahead.shown.clone()) else {
        return Sent::NotSubmitted;
    };
    let (picture, proxy, model, run) = (place.picture.clone(), place.proxy.clone(), place.model.clone(), place.run);
    let bare = bare.filter(|b| fits(b, frame.made));
    if let Some(bare) = bare
        && let Some(place) = ahead.places.get_mut(frame.place)
    {
        // Let go of with the place, behind the last list that reads it.
        place.hold = Some(Box::new((place.hold.take(), bare.clone())));
    }
    let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
    // SAFETY: our fences, lists whose last run has finished, our textures behind the model's run of them,
    // and the window's current buffer on the window's own queue.
    let ready = unsafe {
        (|| -> windows::core::Result<(usize, ID3D12CommandList)> {
            let finished = ahead.laid.GetCompletedValue();
            let at = match ahead.laid_lists.iter().position(|l| l.sent <= finished) {
                Some(at) => at,
                None => {
                    let allocator: ID3D12CommandAllocator = host.device.CreateCommandAllocator(kind)?;
                    let list: ID3D12GraphicsCommandList = host.device.CreateCommandList(0, kind, &allocator, None)?;
                    list.Close()?;
                    ahead.laid_lists.push(OwnList { allocator, list, sent: 0 });
                    ahead.laid_lists.len() - 1
                }
            };
            let own = &ahead.laid_lists[at];
            own.allocator.Reset()?;
            own.list.Reset(&own.allocator, None)?;
            let list = &own.list;
            list.ResourceBarrier(&[transition(back, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_DEST)]);
            change(list, &pass, frame, frame.slot, [&picture, &proxy, &model, &shown], back);
            if let Some(bare) = bare {
                change_bare(list, &pass, frame, [&proxy, &model, &shown], bare);
            }
            over(list, bare.is_some());
            list.ResourceBarrier(&[transition(back, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PRESENT)]);
            list.Close()?;
            let cast = list.cast()?;
            take_turn(ahead, queue)?;
            queue.Wait(&ahead.fence, run)?;
            Ok((at, cast))
        })()
    };
    let (at, list) = match ready {
        Ok(ready) => ready,
        Err(e) => {
            crate::pacing::unpaced!(warn, error = %e, "neural rendering (picture stage): not laid on the window's buffer");
            return Sent::NotSubmitted;
        }
    };
    let value = ahead.laid_sent + 1;
    // SAFETY: a closed list on the window's own queue, and our fence behind it.
    let sent = unsafe {
        crate::residency::execute(queue, &[Some(list)]).and_then(|()| queue.Signal(&ahead.laid, value))
    };
    if let Err(e) = sent {
        // It may run, and nothing says when it is done: what it names is never let go.
        std::mem::forget(ahead.laid_lists.swap_remove(at));
        std::mem::forget(std::mem::take(&mut ahead.places));
        std::mem::forget(shown);
        give_up(format!("a list on the window's queue could not be followed ({e})"));
        return Sent::Unfenced;
    }
    ahead.laid_sent = value;
    ahead.laid_lists[at].sent = value;
    ahead.places[frame.place].read = value;
    Sent::Submitted
}
