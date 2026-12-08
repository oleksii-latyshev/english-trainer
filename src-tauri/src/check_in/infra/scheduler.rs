use crate::check_in::CheckInService;
use std::time::Duration;

const TICK: Duration = Duration::from_secs(60);

pub fn start_scheduler(service: CheckInService) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("check-in-scheduler".into())
        .spawn(move || loop {
            if let Err(error) = service.refresh_widget() {
                crate::diagnostics::log(
                    "check-in",
                    format_args!("Could not refresh the widget: {error}"),
                );
            }
            std::thread::sleep(TICK);
            if let Err(error) = service.tick() {
                crate::diagnostics::log(
                    "check-in",
                    format_args!("Could not plan a nudge: {error}"),
                );
            }
        })
        .map(|_| ())
}
