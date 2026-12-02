use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");

    write_editor_migrations();
}

// `laravel::db::migrations!` embeds the migration files through a proc macro, which
// rust-analyzer can't follow. Declaring them as plain modules for test builds gives the
// editor completion and hover in `database/migrations` (see `editor_migrations` in lib.rs).
fn write_editor_migrations() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let out_dir = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let migrations = PathBuf::from(manifest_dir).join("database/migrations");

    let mut paths: Vec<PathBuf> = fs::read_dir(&migrations)
        .expect("database/migrations is readable")
        .map(|entry| entry.expect("migration entry is readable").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    paths.sort();

    let modules: String = paths
        .iter()
        .map(|path| {
            let stem = path.file_stem().expect("migration has a file name").to_string_lossy();
            format!("#[path = {:?}]\nmod m_{stem};\n", path.display().to_string())
        })
        .collect();

    fs::write(PathBuf::from(out_dir).join("editor_migrations.rs"), modules).expect("OUT_DIR is writable");
}
