mod calc;
mod desktop;
mod exec;
mod scripts;
mod search;
mod ui;
#[cfg(test)]
mod usage;
mod visibility;

use std::time::Instant;

fn main() -> gtk4::glib::ExitCode {
    let start_time = Instant::now();
    ui::run(start_time)
}
