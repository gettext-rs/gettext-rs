extern crate ctest;

use std::env;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

fn main() {
    let mut cfg = ctest::TestGenerator::new();
    // Windows-only types are not accessible from the generated tests
    cfg.skip_private(true);

    let target = env::var("TARGET").unwrap();
    if target.contains("freebsd") {
        cfg.include("/usr/local/include");
    }

    if let Ok(out) = env::var("DEP_GETTEXT_INCLUDE") {
        cfg.include(&out);
    }

    cfg.header("locale.h");
    cfg.header("libintl.h");

    // Skip ptr check because the symbol name is different between glibc
    // implementation and static lib.
    // eg. gettext is libintl_gettext in static lib
    if env::var_os("GETTEXT_SYSTEM").is_none()
        || target.contains("windows")
        || target.contains("cygwin")
        || target.contains("apple")
    {
        println!("Skipping ptr check");
        cfg.skip_fn_ptrcheck(|_| true);
    }

    ctest::generate_test(&mut cfg, "../gettext-sys/lib.rs", "all.rs")
        .expect("Failed to generate tests");

    // Check that we can find and run gettext binary
    let cmd = if let Some(bin) = env::var_os("DEP_GETTEXT_BIN") {
        Path::new(&bin).join("gettext")
    } else {
        PathBuf::from("gettext")
    };
    let c = Command::new(&cmd).arg("--version").spawn();
    if let Ok(mut child) = c {
        assert!(child.wait().unwrap().success());
    } else {
        println!("Could not run {}", cmd.display());
        process::exit(1);
    }
}
