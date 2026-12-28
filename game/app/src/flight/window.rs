//! Only interactive play reaches the native window and device adapters.
//! Test and recording commands share Session but never open this host.
mod navigation;
mod pacing;
mod pointer;
pub(super) mod zoom;
use super::{
    Result,
    archive::{Archive, DanceStore, LevelStore, RecordStore},
    court, districts,
    gpu::{Frame, Metal, Renderer, render_size},
    hud::Hud,
    input::{Action, TRIGGER_PRESS},
    mesh::Mesh,
    panel::Panel,
    scene,
    session::Session,
    sound::{Cue, Sound},
};
use gilrs::{Button, EventType, Gilrs};
use glam::{Vec2, vec2};
use pacing::{Change, Display};
use std::{
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use wgpu::{self as w, CurrentSurfaceTexture as Current};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode as Key, PhysicalKey},
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};

pub(super) fn play() -> Result<()> {
    let events = EventLoop::new()?;
    let mut app = App {
        live: None,
        error: None,
    };
    events.run_app(&mut app)?;
    if let Some(err) = app.error {
        return Err(err);
    }
    Ok(())
}

fn viewer_repeat(s: &Session, key: Key) -> bool {
    if s.journal_open() {
        return matches!(
            key,
            Key::ArrowUp
                | Key::ArrowDown
                | Key::Comma
                | Key::Period
                | Key::Equal
                | Key::Minus
                | Key::NumpadAdd
                | Key::NumpadSubtract
        );
    }
    #[cfg(not(feature = "dev-viewer"))]
    {
        let _ = key;
        false
    }
    #[cfg(feature = "dev-viewer")]
    if s.menu.is_some() || s.inspect.is_none() {
        return false;
    }
    #[cfg(feature = "dev-viewer")]
    match key {
        Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown => s.gallery.open && !s.hidden,
        Key::Backspace => s.searching(),
        Key::Comma
        | Key::Period
        | Key::Equal
        | Key::Minus
        | Key::NumpadAdd
        | Key::NumpadSubtract => !s.searching(),
        _ => false,
    }
}

fn continuous(s: &Session) -> bool {
    let shattering = s.panel == Panel::Broken && !s.options.steady && s.fracture_age < 1.6;
    if s.menu.is_some() {
        return shattering || s.fitting_needs_frame();
    }
    // A frozen scene redraws on demand. The pad is still polled and pointer,
    // keyboard, resize and save events explicitly invalidate the frame.
    #[cfg(feature = "dev-viewer")]
    let running = s.inspect.as_ref().is_none_or(|study| study.playing);
    #[cfg(not(feature = "dev-viewer"))]
    let running = true;
    running || s.controls.orbit() != Vec2::ZERO || s.notice().is_some()
}

struct App {
    live: Option<Live>,
    error: Option<Box<dyn std::error::Error>>,
}
impl App {
    fn fail(&mut self, events: &ActiveEventLoop, error: Box<dyn std::error::Error>) {
        self.error = Some(error);
        events.exit();
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.live.is_some() {
            return;
        }
        match Live::open(events) {
            Ok(live) => self.live = Some(live),
            Err(error) => self.fail(events, error),
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(w) = &mut self.live else {
            return;
        };
        if id != w.window.id() {
            return;
        }
        if let Err(error) = w.event(event) {
            self.fail(events, error);
            return;
        }
        if w.session.quit {
            events.exit();
            return;
        }
        w.sync();
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let Some(w) = &mut self.live
            && let DeviceEvent::MouseMotion { delta } = event
            && w.captured
            && w.display.active()
        {
            let motion = vec2(delta.0 as f32, delta.1 as f32);
            w.pointer.aim(motion);
            w.session
                .mouse_look(motion * 0.00255, w.last.elapsed().as_secs_f64());
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if let Some(w) = &mut self.live {
            w.poll_pads();
            #[cfg(any(debug_assertions, feature = "live-tuning", test))]
            if w.session.poll_tuning() {
                w.window.request_redraw();
            }
            if w.session.quit {
                events.exit();
                return;
            }
            w.sync();
            let (flow, redraw) = w.display.schedule(&w.session, w.last, Instant::now());
            events.set_control_flow(flow);
            if redraw {
                w.window.request_redraw();
            }
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(w) = &mut self.live {
            w.release();
        }
    }
}

// On macOS gilrs stamps HID events on its own thread. Use the age of the
// packet, keeping the simulation clock monotonic even if wall time changes.
fn pad_offset(elapsed: Duration, polled: SystemTime, emitted: SystemTime) -> f64 {
    let age = polled.duration_since(emitted).unwrap_or_default();
    elapsed.saturating_sub(age).as_secs_f64()
}

// Packets after a resume in the same controller poll belong to the new
// frame. Waiting for the next redraw can add the entire frozen viewer age.
fn pad_resumed(paused: bool, was_viewing: bool, s: &Session) -> bool {
    paused || was_viewing && !s.viewing()
}

// Only an active combat opportunity may share the capture click. A perch
// trade or an invitation still requires a deliberate second click.
fn primary_click(s: &mut Session, captured: bool, since: f64) {
    let timed = s.practice.as_ref().is_some_and(|t| t.drill.loose > 0.)
        || s.night
            .as_ref()
            .and_then(|n| n.ox.as_ref())
            .is_some_and(|o| o.loose > 0. || o.check_open(&s.game) && !s.gesture.charging());
    let invitation = s
        .night
        .as_ref()
        .is_some_and(|n| super::guidance::outing::action(s, n, s.game.pose).is_some());
    if captured || timed || invitation {
        s.queue(Action::Strike, since);
    }
    s.want_mouse = true;
}

fn bind_pad(s: &mut Session, index: usize, button: Button) {
    let rebound =
        s.panel == Panel::Pad && button != Button::Start && s.keys.bind_pad(index, button);
    if rebound {
        s.coach.rebound();
    }
    if button == Button::Start || rebound {
        s.binding = None;
        s.reserved = false;
    } else if s.panel == Panel::Pad {
        s.reserved = true;
    }
}

struct Live {
    window: Arc<Window>,
    instance: w::Instance,
    surface: w::Surface<'static>,
    config: w::SurfaceConfiguration,
    gpu: Metal,
    renderer: Renderer,
    moving: Mesh,
    hud: Hud,
    sound: Sound,
    pads: Option<Gilrs>,
    session: Session,
    archive: Archive,
    wheel_save: zoom::WheelSave,
    book: RecordStore,
    levels: LevelStore,
    dance: DanceStore,
    broken: bool,
    display: Display,
    captured: bool,
    listening: bool,
    replay: Option<(u64, bool)>,
    navigation: navigation::Navigation,
    pointer: pointer::Pointer,
    last: Instant,
    /// The layout the baked court-drawn sets were drawn from.
    drawn_layout: cf_gameplay::flight::layout::Layout,
}

impl Live {
    fn open(events: &ActiveEventLoop) -> Result<Self> {
        let attrs = Window::default_attributes()
            .with_title("Chimeflock")
            .with_inner_size(LogicalSize::new(1248., 764.))
            .with_min_inner_size(LogicalSize::new(680., 420.))
            .with_active(true);
        let window = Arc::new(events.create_window(attrs)?);
        let instance = w::Instance::default();
        let surface = instance.create_surface(window.clone())?;
        let gpu = Metal::connect(&instance, Some(&surface))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("Metal could not configure the display")?;
        config.format = surface
            .get_capabilities(&gpu.adapter)
            .formats
            .into_iter()
            .find(|f| f.is_srgb())
            .ok_or("Display has no sRGB format")?;
        config.present_mode = w::PresentMode::Fifo;
        config.desired_maximum_frame_latency = 2;
        surface.configure(&gpu.device, &config);
        let archive = Archive::local();
        let book = RecordStore::local();
        let levels = LevelStore::local();
        let dance = DanceStore::local();
        let mut session = Session::welcome_with_records(
            archive.profile(),
            book.profile(),
            archive.combined_notice(&book, true),
        );
        session.levels = levels.profile();
        session.remember_dance(dance.profile());
        let scenery = court::build();
        let hud = Hud::new()?;
        let (width, height) = render_size(config.width, config.height);
        let renderer = Renderer::new(&gpu, config.format, width, height, &scenery, &hud)?;
        let sound = Sound::new();
        session.audio_available = sound.available();
        let pads = Gilrs::new().ok();
        let display = Display::new(window.has_focus(), size);
        window.request_redraw();
        Ok(Self {
            window,
            instance,
            surface,
            config,
            gpu,
            renderer,
            moving: Mesh::moving(),
            hud,
            sound,
            pads,
            session,
            archive,
            wheel_save: zoom::WheelSave::default(),
            book,
            levels,
            dance,
            broken: false,
            display,
            captured: false,
            listening: false,
            replay: None,
            navigation: navigation::Navigation::default(),
            pointer: pointer::Pointer::default(),
            last: Instant::now(),
            drawn_layout: cf_gameplay::flight::layout::EMBEDDED,
        })
    }
    fn release(&mut self) {
        if self.captured {
            let _ = self.window.set_cursor_grab(CursorGrabMode::None);
            self.window.set_cursor_visible(true);
            self.pointer.position = None;
            self.captured = false;
        }
    }
    fn sync(&mut self) {
        self.refresh_audio();
        self.display
            .orbit(&self.session, &mut self.last, Instant::now());
        let inactive = !self.display.active();
        let paused = self.session.menu.is_some() || self.session.viewing() || inactive;
        if !self.session.want_mouse || self.session.pad || paused {
            self.release();
        } else if !self.captured {
            if self.window.set_cursor_grab(CursorGrabMode::Locked).is_ok() {
                self.window.set_cursor_visible(false);
                self.pointer.position = None;
                self.captured = true;
            } else {
                self.session.want_mouse = false;
                self.session.tell("Use the arrow keys to look around");
            }
        }
        let s = &mut self.session;
        self.sound.theme(s.theme());
        self.sound.levels(s.levels);
        let listening = s.listening();
        #[cfg(feature = "dev-viewer")]
        let play = std::mem::take(&mut s.audio.play) && listening;
        #[cfg(not(feature = "dev-viewer"))]
        let play = false;
        let broken = s.panel == Panel::Broken && s.menu.is_some();
        let leaving_break = self.broken && !broken;
        self.broken = broken;
        let replay = s.reel_audio();
        // Do not apply a long pause to the first tick of a new reel or
        // to the player's original flight when leaving inspection.
        let transport_changed = self.replay != replay;
        if transport_changed {
            self.last = Instant::now();
        }
        let retry = std::mem::take(&mut s.cut_audio);
        let flush =
            self.listening != listening || play || leaving_break || transport_changed || retry;
        self.replay = replay;
        self.listening = listening;
        let held = s.menu.is_some() && !listening && !s.viewing() && (s.title || broken);
        // Keep the world silent behind ordinary menus. UI sounds live in
        // their own generation, so the previous landing cannot bleed through.
        let page = s.menu.is_some() && !listening && !held;
        #[cfg(feature = "dev-viewer")]
        let page = page || (listening && s.audio.solo);
        self.sound.transition(
            inactive
                || !s.audio_available
                || s.options.muted
                || (s.menu.is_none() && replay.is_some_and(|(_, audible)| !audible)),
            page,
            flush,
        );
        if let Some(cue) = self.navigation.observe(s, !inactive) {
            self.sound
                .play(cue, if cue == Cue::Confirm { 0.85 } else { 0.72 }, 0.);
        }
        if listening || held {
            self.sound.motion(0., 0., 0.);
            #[cfg(feature = "dev-viewer")]
            if play {
                self.sound
                    .play(s.audio.cue(), 0.94, s.audio.pan as f32 * 0.82);
            }
        }
        // Release capture and publish mute before a checkpoint can touch disk.
        self.wheel_save
            .sync(&mut self.archive, s.profile(), Instant::now());
        self.book.sync(s.records);
        self.levels.sync(s.levels);
        self.dance.follow(&mut self.archive, s.danced(), false);
        if self
            .archive
            .update_notice(&mut self.book, &mut self.levels, s.title, &mut s.save_note)
        {
            self.window.request_redraw();
        }
    }
    fn refresh_audio(&mut self) {
        if pacing::audio_status(&mut self.session, self.sound.available()) {
            self.window.request_redraw();
        }
    }
    fn display_change(&mut self, change: Change) {
        // Discard background button presses before the first active poll.
        if !self.display.active() {
            self.poll_pads();
            self.navigation.observe(&self.session, false);
        }
        self.display
            .change(change, &mut self.session, &mut self.last, Instant::now());
        if !self.display.active() {
            self.pointer = pointer::Pointer::default();
        }
    }
    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.display_change(Change::Size(size));
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.gpu.device, &self.config);
        let (w, h) = render_size(size.width, size.height);
        self.renderer.resize(&self.gpu, w, h);
        self.window.request_redraw();
    }
    fn event(&mut self, event: WindowEvent) -> Result<()> {
        self.refresh_audio();
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => self.session.quit = true,
            WindowEvent::Resized(size) => self.resize(size),
            WindowEvent::Focused(value) => {
                self.display_change(Change::Focus(value));
                self.window.request_redraw();
            }
            WindowEvent::Occluded(value) => {
                self.display_change(Change::Occlusion(value));
                self.window.request_redraw();
            }
            WindowEvent::RedrawRequested if self.display.can_draw(Instant::now()) => self.draw()?,
            _ if !self.display.active() => {}
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if let PhysicalKey::Code(key) = event.physical_key
                    && (!event.repeat || viewer_repeat(&self.session, key))
                {
                    let down = event.state == ElementState::Pressed;
                    if down {
                        self.pointer.interrupt();
                    }
                    if down && self.session.viewer_text(event.text.as_deref()) {
                        self.session.key_at(key, true, 0.);
                    } else if key == Key::KeyF && down && self.session.binding.is_none() {
                        let fullscreen = self
                            .window
                            .fullscreen()
                            .is_none()
                            .then_some(Fullscreen::Borderless(None));
                        self.window.set_fullscreen(fullscreen);
                    } else {
                        let paused = self.session.menu.is_some();
                        self.session
                            .key_at(key, down, self.last.elapsed().as_secs_f64());
                        if paused {
                            self.last = Instant::now();
                        }
                    }
                    self.window.request_redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.pointer.position = None;
                if self.session.journal_open() {
                    let hovered = self.session.folio.over.is_some();
                    self.session.folio.release();
                    if hovered {
                        self.window.request_redraw();
                    }
                }
                #[cfg(feature = "dev-viewer")]
                if self.session.gallery.over.take().is_some() {
                    self.window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } if !self.captured => {
                let next = vec2(
                    position.x as f32 / self.config.width as f32,
                    position.y as f32 / self.config.height as f32,
                );
                if self.session.journal_open() {
                    if pacing::journal_move(
                        &mut self.session,
                        &mut self.pointer.position,
                        next,
                        self.hud.extent(),
                    ) {
                        self.window.request_redraw();
                    }
                    return Ok(());
                }
                #[cfg(feature = "dev-viewer")]
                if self.session.inspect.is_some() && self.session.menu.is_none() {
                    let hover = self.session.gallery.over;
                    self.session.gallery_move(Some(next), self.hud.extent());
                    if hover != self.session.gallery.over
                        || self.session.gallery.dragging
                        || self
                            .session
                            .inspect
                            .as_ref()
                            .is_some_and(|study| study.held)
                    {
                        self.window.request_redraw();
                    }
                }
                if let Some(previous) = self.pointer.position.replace(next) {
                    self.session.mouse_drag((next - previous) * vec2(5.3, 3.75));
                }
                if self.session.menu.is_some()
                    && !self.session.recovering()
                    && self.session.binding.is_none()
                    && let Some((selection, _)) = self.hud.menu_at(self.session.panel, next)
                    && (self.session.menu != Some(selection) || self.session.pad)
                {
                    self.session.pad = false;
                    self.session.menu = Some(selection);
                    self.window.request_redraw();
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                let now = Instant::now();
                if state == ElementState::Pressed {
                    self.pointer.press(
                        &mut self.session,
                        &self.hud,
                        button,
                        self.captured,
                        now,
                        &mut self.last,
                    );
                } else {
                    self.pointer
                        .release(&mut self.session, &self.hud, button, now, &mut self.last);
                }
                self.window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let step = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 68.,
                };
                if self.session.menu.is_none() {
                    if let Some(step) = zoom_step(step) {
                        if !self.session.viewer_wheel(
                            self.pointer.position,
                            self.hud.extent(),
                            step,
                        ) {
                            self.wheel_save
                                .scroll(&mut self.session, step, Instant::now());
                        }
                        self.window.request_redraw();
                    }
                } else if self.navigation.wheel(&mut self.session, step) {
                    self.window.request_redraw();
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn poll_pads(&mut self) -> bool {
        self.refresh_audio();
        let Some(pads) = &mut self.pads else {
            return false;
        };
        let mut changed = false;
        let now = Instant::now();
        let polled = SystemTime::now();
        while let Some(event) = pads.next_event() {
            if !self.display.active() {
                self.navigation.inactive(event.event);
                continue;
            }
            changed = true;
            let s = &mut self.session;
            let paused = s.menu.is_some();
            let viewing = s.viewing();
            let since = pad_offset(now.saturating_duration_since(self.last), polled, event.time);
            match event.event {
                // Pad prompts can switch back to the keyboard while an axis
                // or trigger is still held. Drop both the queue and the axes.
                EventType::Disconnected => {
                    self.navigation = navigation::Navigation::default();
                    s.suspend();
                    s.pad = false;
                }
                EventType::ButtonPressed(button, _) => {
                    self.pointer.interrupt();
                    s.pad = true;
                    if !(paused || button == Button::DPadUp && s.root_panel() == Panel::Journey) {
                        s.want_mouse = false;
                    }
                    if let Some(index) = s.binding {
                        bind_pad(s, index, button);
                    } else if button == Button::Start && s.viewing() && !paused {
                        s.viewer_button(button);
                    } else if button == Button::Start {
                        if paused {
                            s.back();
                        } else {
                            s.pause(true);
                        }
                    } else if paused {
                        s.menu_button(button);
                    } else if s.viewing() {
                        s.viewer_button(button);
                    } else {
                        match button {
                            Button::DPadUp if s.root_panel() == Panel::Journey => s.open_journal(),
                            Button::RightThumb => s.queue(Action::Recenter, since),
                            Button::Select => s.reset(),
                            Button::North => s.hidden ^= true,
                            _ => s.queue(Action::Button(s.keys.button(button), true), since),
                        }
                    }
                    // A release can arrive in this same batch, before sync.
                    self.navigation.handoff(s, true);
                }
                EventType::ButtonReleased(button, _) => {
                    s.queue(Action::Button(s.keys.button(button), false), since);
                }
                // A resting stick can continue sending tiny changes. Let go
                // of paused controls without waking the renderer for each one.
                EventType::ButtonChanged(button, value, _)
                    if self.navigation.trigger(s, button, value) =>
                {
                    continue;
                }
                EventType::ButtonChanged(button, value, _) if paused => {
                    s.queue(Action::Analog(button, value), since);
                    continue;
                }
                EventType::AxisChanged(axis, value, _) => {
                    let moving = s.fitting_needs_frame();
                    if self.navigation.stick_input(s, axis, value, since) {
                        if !moving && s.fitting_needs_frame() {
                            self.last = now;
                        }
                        self.window.request_redraw();
                    }
                    continue;
                }
                EventType::ButtonChanged(button, value, _) if !s.viewing() => {
                    let threshold = match button {
                        Button::RightTrigger2 => TRIGGER_PRESS,
                        Button::LeftTrigger2 => 0.18,
                        _ => continue,
                    };
                    // A half squeeze can move the mask before gilrs sends
                    // ButtonPressed. Change the hints on that first input.
                    if value.is_finite() && value > threshold {
                        s.pad = true;
                        s.want_mouse = false;
                    }
                    s.queue(Action::Analog(button, value), since)
                }
                _ => continue,
            }
            if pad_resumed(paused, viewing, s) {
                self.last = now;
            }
            self.window.request_redraw();
        }
        changed
    }

    fn retry_draw(&mut self) {
        // The driver may have waited for a drawable. Drain HID timestamps
        // before the same fixed steps used by an ordinary redraw.
        if self.poll_pads() {
            self.sync();
        }
        self.display.timeout(
            &mut self.session,
            &mut self.last,
            Instant::now(),
            |cue, weight, pan| self.sound.play(cue, weight, pan),
        );
    }

    fn draw(&mut self) -> Result<()> {
        let (image, reconfigure) = match self.surface.get_current_texture() {
            Current::Success(texture) => (texture, false),
            Current::Suboptimal(texture) => (texture, true),
            Current::Occluded => {
                self.display_change(Change::SurfaceHidden);
                return Ok(());
            }
            Current::Timeout => {
                self.retry_draw();
                return Ok(());
            }
            Current::Lost | Current::Outdated => {
                self.surface = self.instance.create_surface(self.window.clone())?;
                self.resize(self.window.inner_size());
                self.retry_draw();
                return Ok(());
            }
            Current::Validation => return Err("Metal surface validation failed".into()),
        };
        self.display_change(Change::Acquired);
        // Drain events that arrived while waiting for a drawable before
        // advancing any of this frame's catch-up ticks.
        if self.poll_pads() {
            // A controller can leave the fracture or start a new chapter
            // here. Flush the old mix before sending the first new cue.
            self.sync();
        }
        let now = Instant::now();
        let delta = if self.display.active() {
            now.duration_since(self.last).as_secs_f64()
        } else {
            0.
        };
        self.last = now;
        let aspect = self.config.width as f32 / self.config.height as f32;
        let (pose, view) = if self.session.viewing() {
            // A single redraw can cross a loop and include the first few
            // ticks of the next performance. Cut the mixer before sending
            // the new opening. Keep every tick even on a slow redraw.
            let mut events = Vec::new();
            let frame = self.session.advance(delta, aspect, |cue, weight, pan| {
                events.push((cue, weight, pan));
            });
            if self.replay != self.session.reel_audio() {
                self.sync();
            } else {
                self.sound.theme(self.session.theme());
            }
            for (cue, weight, pan) in events {
                self.sound.play(cue, weight, pan);
            }
            frame
        } else {
            self.session.advance(delta, aspect, |cue, weight, pan| {
                self.sound.play(cue, weight, pan)
            })
        };
        #[cfg(feature = "dev-viewer")]
        let gallery = &mut self.session.gallery;
        #[cfg(feature = "dev-viewer")]
        if let Some((save, plate)) = gallery.preset.take() {
            gallery.notice = gallery.study.tuning.local(plate, save);
        }
        let s = &self.session;
        let audio = &self.sound;
        if s.menu.is_none() && s.reel_audio().is_none_or(|(_, audible)| audible) {
            #[cfg(feature = "dev-viewer")]
            let replay_menu = s
                .inspect
                .as_ref()
                .and_then(|i| i.replay())
                .is_some_and(|r| r.menu.is_some());
            #[cfg(not(feature = "dev-viewer"))]
            let replay_menu = false;
            if replay_menu {
                audio.motion(0., 0., 0.);
            } else {
                audio.motion(pose.velocity.length(), pose.velocity.y, pose.scatter);
            }
        }
        let world = s.world();
        scene::animate(&mut self.moving, world, pose, view);
        self.hud
            .draw(s, pose, view, self.captured, !audio.available());
        // A run that starts with a reloaded layout gets matching
        // scenery in the same frame its rules first use it.
        let running = &s.game.layout;
        if *running != self.drawn_layout {
            for place in districts::FROM_THE_COURT {
                let mesh = districts::bake_in(place, running);
                self.renderer.rebake(&self.gpu, place, &mesh);
            }
            self.drawn_layout = *running;
        }
        let dest = image.texture.create_view(&Default::default());
        self.renderer.frame(
            &self.gpu,
            &dest,
            Frame::new(world, pose, view, &self.moving, &self.hud),
        );
        self.window.pre_present_notify();
        self.gpu.queue.present(image);
        if reconfigure {
            self.resize(self.window.inner_size());
        }
        Ok(())
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        self.archive.flush(self.session.profile());
        self.book.flush(self.session.records);
        self.levels.flush(self.session.levels);
        self.dance
            .follow(&mut self.archive, self.session.danced(), true);
        self.release();
    }
}

/// The zoom a wheel event asks for, at most three lines either way. A
/// sideways trackpad swipe or a momentum packet carries no vertical step and
/// asks for none.
fn zoom_step(step: f32) -> Option<f32> {
    (step.is_finite() && step != 0.).then_some(step.clamp(-3., 3.))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A sideways trackpad swipe or a momentum packet has no vertical step.
    // It is not a zoom, and neither is a step that is not a number.
    #[test]
    fn a_wheel_event_with_no_vertical_step_is_not_a_zoom() {
        for step in [0., -0., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(zoom_step(step), None, "{step}");
        }
        assert_eq!(zoom_step(0.5), Some(0.5));
        assert_eq!(zoom_step(-7.), Some(-3.));
    }

    #[test]
    fn an_uncaptured_click_takes_a_rescue_but_never_a_perch_or_idle_action() -> Result<()> {
        use cf_gameplay::flight::journey::{Place, Progress};
        let mut s = Session::default();
        for place in [Place::Aviary, Place::Square] {
            s.resume_journey(Progress {
                place,
                fitted: true,
                through: true,
                ..Progress::default()
            });
            for captured in [false, true] {
                primary_click(&mut s, captured, 0.);
                s.timeline.apply(&mut s.controls);
                assert!(s.want_mouse);
                assert_eq!(s.controls.take_strike(), captured);
            }
        }
        s.night
            .as_mut()
            .and_then(|n| n.ox.as_mut())
            .ok_or("Missing bell")?
            .loose = 0.2;
        primary_click(&mut s, false, 0.);
        s.timeline.apply(&mut s.controls);
        assert!(s.controls.take_strike());
        assert!(!s.controls.take_strike());
        Ok(())
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn held_repeat_is_limited_to_viewer_navigation() {
        let mut s = Session::default();
        assert!(!viewer_repeat(&s, Key::Period));
        s.key(Key::KeyI, true);
        for key in [
            Key::Comma,
            Key::Period,
            Key::Equal,
            Key::PageDown,
            Key::ArrowUp,
        ] {
            assert!(viewer_repeat(&s, key));
        }
        for key in [Key::Enter, Key::Space, Key::KeyI, Key::KeyM, Key::KeyR] {
            assert!(!viewer_repeat(&s, key));
        }
        s.key(Key::Slash, true);
        assert!(viewer_repeat(&s, Key::Backspace));
        assert!(!viewer_repeat(&s, Key::Period));
        assert!(!viewer_repeat(&s, Key::KeyM));
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn a_paused_scene_only_needs_frames_for_motion_and_transient_notices() {
        let mut s = Session::default();
        assert!(continuous(&s));
        s.key(Key::KeyI, true);
        assert!(!continuous(&s));
        s.key(Key::KeyH, true);
        s.key(Key::ArrowRight, true);
        assert!(continuous(&s));
        s.key(Key::ArrowRight, false);
        assert!(!continuous(&s));
        s.tell("Sound off");
        assert!(continuous(&s));
        for _ in 0..20 {
            s.advance(0.1, 1.6, |_, _, _| {});
        }
        assert!(!continuous(&s));
        s.key(Key::Space, true);
        assert!(continuous(&s));
        s.key(Key::Space, true);
        assert!(!continuous(&s));
        s.key(Key::Escape, true);
        assert!(continuous(&s));
    }

    #[test]
    fn a_live_sleeve_prompt_takes_the_first_click_without_awarding_a_bell() -> Result<()> {
        use cf_gameplay::flight::{HZ, ceremony::rehearsal::DuelReel};
        let mut s = Session::default();
        let lesson = DuelReel::Check;
        let (progress, ticks) = lesson.start();
        s.resume_journey(progress);
        let mut sounds = Vec::new();
        for tick in 0..ticks {
            let n = s.night.as_ref().ok_or("no square")?;
            let (input, open) = lesson.input(tick, n, &s.game);
            super::super::pilot::feed(&mut s, input, false);
            if open {
                primary_click(&mut s, false, 0.);
            }
            s.advance(1. / f64::from(HZ), 1.6, |cue, _, _| {
                sounds.push(cue);
            });
            if open {
                assert!(s.want_mouse);
                let ox = s
                    .night
                    .as_ref()
                    .and_then(|j| j.ox.as_ref())
                    .ok_or("no ox")?;
                assert!(
                    ox.check_age().is_finite(),
                    "The click captured the mouse but lost the check"
                );
                assert!(!ox.answered);
                assert_eq!(sounds.iter().filter(|c| **c == Cue::Check).count(), 1);
                assert!(!sounds.contains(&Cue::Answer));
                return Ok(());
            }
        }
        Err("The sleeve demonstration never reached the plant".into())
    }

    #[test]
    fn a_reserved_controller_binding_explains_the_rejection_and_keeps_waiting() {
        let mut s = Session::default();
        s.panel = Panel::Pad;
        s.binding = Some(0);
        let defaults = s.keys;
        bind_pad(&mut s, 0, Button::Select);
        assert!(s.reserved && s.binding == Some(0) && s.keys == defaults);
        bind_pad(&mut s, 0, Button::West);
        assert!(!s.reserved && s.binding.is_none());
    }

    #[cfg(feature = "dev-viewer")]
    #[test]
    fn the_packet_after_leaving_a_frozen_viewer_starts_in_the_live_frame() {
        let mut s = Session::default();
        s.resume_journey(Default::default());
        s.key(Key::KeyI, true);
        assert!(s.inspect.is_some() && s.menu.is_none());
        assert!(!pad_resumed(false, true, &s));
        s.gallery_pad(Button::East);
        assert!(s.inspect.is_none() && s.menu.is_none());
        assert!(pad_resumed(false, true, &s));
        assert!(!pad_resumed(false, false, &s));
    }

    #[test]
    fn queued_pad_events_keep_their_offset_within_the_current_frame() {
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(4);
        let since = Duration::from_millis(33);
        let poll = start + since;
        let offset = |ms| pad_offset(since, poll, start + Duration::from_millis(ms));
        assert_eq!(offset(12), 0.012);
        assert_eq!(offset(25), 0.025);
        // Older packets and a clock correction cannot schedule an input
        // outside the unconsumed interval.
        assert_eq!(pad_offset(since, poll, SystemTime::UNIX_EPOCH), 0.);
        assert_eq!(offset(50), 0.033);
    }
}
