use slint::ComponentHandle;

pub fn run() -> Result<(), slint::PlatformError> {
    crate::AppWindow::new()?.run()
}
