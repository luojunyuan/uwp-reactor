#![windows_subsystem = "windows"]

#[path = "../../start.rs"]
mod start;

mod controls;
mod pages;
mod registry;
mod router;
mod shell;

fn main() {
    start::run::<shell::Gallery>();
}
