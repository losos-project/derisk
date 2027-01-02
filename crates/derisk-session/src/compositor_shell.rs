//! The compositor's side of the session.

use std::time::{Duration, Instant};

use mcsapi::WindowId;
use mcsapi_compositor::{
    self as compositor, Blur, Capture, ClientRequest, Command, Display, Hold, KeyInput, KeyRoute,
    OutputTiming, Placement, Press, Reserved, TextField, WindowHint, WorkspaceInfo,
    a11y::{Snapshot, Subtree},
    accesskit::{self, NodeId},
    canvas::{Canvas, Painter, Pos2, Rect},
};

use super::session::Session;

/// What the compositor asks of the session. Longer answers are methods of
/// the same name on [`Session`], each in the module it is about.
impl compositor::Shell for Session {
    fn runtime_exited(&mut self, argv: &[String], success: bool) {
        self.lock_exited(argv, success);
    }
    fn map_window(&mut self, app_id: &str, title: &str) -> WindowId {
        self.shell.insert_window(app_id, title)
    }
    fn set_app_id(&mut self, window: WindowId, app_id: &str) {
        self.set_app_id(window, app_id);
    }
    fn unmap_window(&mut self, window: WindowId) {
        self.unmap_window(window);
    }
    fn window_process(&mut self, window: WindowId, pid: u32) {
        self.window_process(window, pid);
    }
    fn window_waits(&mut self, process: u32) -> Option<(i32, i32)> {
        self.ready_waits(process)
    }
    fn waiting_drew(&mut self, process: u32) {
        self.ready.list.drew(process, Instant::now());
    }
    fn window_responding(&mut self, window: WindowId, responding: bool) {
        self.window_responding(window, responding);
    }
    fn window_sandbox(&mut self, window: WindowId, sandbox: &compositor::Sandbox) {
        self.window_sandbox(window, sandbox);
    }
    fn set_displays(&mut self, displays: &[Display]) {
        self.set_displays(displays);
    }
    fn set_output(&mut self, size: (i32, i32)) {
        self.set_output(size);
    }
    fn set_reserved(&mut self, reserved: Reserved) {
        self.set_reserved(reserved);
    }
    fn focused(&self) -> Option<WindowId> {
        self.focused()
    }
    fn placements(&self) -> Vec<Placement> {
        self.placements()
    }
    fn set_title(&mut self, window: WindowId, title: &str) {
        let _ = self.shell.set_title(window, title);
    }
    fn focus(&mut self, window: WindowId) {
        self.focus(window);
    }
    fn session_started(&mut self, wayland_display: &str) {
        self.session_started(wayland_display);
    }
    fn tick(&mut self) {
        self.tick();
    }
    fn gpui_pictures(&mut self, pictures: &compositor::GpuiPictures) {
        self.gpui_pictures(pictures);
    }
    fn chrome_wants_pointer(&self, at: (i32, i32)) -> bool {
        self.chrome_wants_pointer(at)
    }
    fn hold_press(&mut self, from: (i32, i32), to: (i32, i32)) -> Hold {
        self.hold_press(from, to)
    }
    fn pointer_down(&mut self, at: (i32, i32), time_ms: u64) -> Press {
        self.pointer_down(at, time_ms)
    }
    fn pointer_motion(&mut self, at: (i32, i32)) {
        self.pointer_motion(at);
    }
    fn pointer_up(&mut self) {
        self.pointer_up();
    }
    fn key(&mut self, key: &KeyInput) -> KeyRoute {
        self.key(key)
    }
    fn layout_switched(&mut self, name: &str) {
        self.layout_switched(name);
    }
    fn client_request(&mut self, window: WindowId, request: ClientRequest) {
        self.client_request(window, request);
    }
    fn needs_frame(&mut self) -> bool {
        self.needs_frame()
    }
    fn paint_background(&mut self, painter: &Painter, _screen: Rect) {
        self.paint_background(painter);
    }
    fn paint_decoration(&mut self, painter: &Painter, placement: &Placement) {
        self.paint_decoration(painter, placement);
    }
    fn paint_agent_label(&mut self, painter: &Painter, at: Pos2, label: &str) {
        self.caption(painter, at, label);
    }
    fn wants_window_pictures(&self) -> bool {
        self.wants_window_pictures()
    }
    fn window_pictures(&mut self, pictures: Option<compositor::WindowPictures>) {
        self.stage.pictures = pictures;
    }
    fn chrome(&mut self, canvas: &Canvas, elapsed_ms: u32) {
        self.chrome(canvas, elapsed_ms);
    }
    fn blur_regions(&self) -> Vec<Blur> {
        self.blur_regions()
    }
    fn frame_interval(&self, timing: &OutputTiming) -> Duration {
        self.frame_interval(*timing)
    }
    fn spawn_argv(&mut self, app: &str) -> Vec<String> {
        self.spawn_argv(app)
    }
    fn take_commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }
    fn access_subtrees(&mut self) -> Vec<Subtree> {
        self.access_subtrees()
    }
    fn access_action(
        &mut self,
        window: WindowId,
        node: NodeId,
        action: accesskit::Action,
        value: Option<&str>,
    ) {
        self.access_action(window, node, action, value);
    }
    fn described(&mut self, request: u64, tree: Snapshot) {
        self.described(request, tree);
    }
    fn enhanced_assistance_started(&mut self) {
        self.on_enhanced_assistance_started();
    }
    fn enhanced_assistance_stopped(&mut self, reason: mcsapi_compositor::StopReason) {
        self.on_enhanced_assistance_stopped(reason);
    }
    fn enhanced_assistance_taken_over(&mut self, taken: bool) {
        self.on_enhanced_assistance_taken_over(taken);
    }
    fn captured(&mut self, request: u64, frame: std::result::Result<Capture, String>) {
        self.captured(request, frame);
    }
    fn input_source(&mut self, synthetic: bool) {
        self.shell.set_synthetic_input(synthetic);
    }
    fn window_hint(&mut self, window: WindowId, hint: WindowHint) {
        self.window_hint(window, &hint);
    }
    fn bell(&mut self, window: Option<WindowId>) {
        self.bell(window);
    }
    fn may_come_forward(&self, process: u32) -> bool {
        self.tray.just_clicked(process)
    }
    fn activate(&mut self, window: WindowId) {
        self.activate(window);
    }
    fn inhibit_shortcuts(&mut self, window: WindowId) -> bool {
        self.may_hold_keys(window)
    }
    fn keeps_key(&self, key: &KeyInput) -> bool {
        self.is_fullscreen_key(key)
    }
    /// Shown in the top bar, so a screen that does not dim has a reason.
    fn idle_inhibited(&mut self, inhibited: bool) {
        self.window_keeps_awake(inhibited);
    }
    fn session_locked(&mut self, locked: bool) {
        self.session_locked(locked);
    }
    fn workspaces(&self) -> Vec<WorkspaceInfo> {
        self.workspaces()
    }
    fn activate_workspace(&mut self, id: &str) {
        self.activate_workspace(id);
    }
    fn text_input(&mut self, field: Option<TextField>) {
        self.text_input(field);
    }
}
