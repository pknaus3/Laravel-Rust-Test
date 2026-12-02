mod app;
pub mod config;
mod console;
pub mod events;
pub mod http;
pub mod listeners;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};

#[cfg(test)]
#[allow(dead_code, clippy::duplicate_mod)]
mod editor_migrations {
    include!(concat!(env!("OUT_DIR"), "/editor_migrations.rs"));
}
