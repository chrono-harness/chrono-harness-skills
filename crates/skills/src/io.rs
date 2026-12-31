//! Filesystem, process and terminal bindings. The parent supplies a trusted,
//! stable project directory. The output is never opened for in-place writes.
use super::{accepted, execute, mode, status, Report};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, Stdio};

pub const ARGS: &[&str] = &[
    "--no-cheating",
    "--no-external-by-default",
    "--crate-type=lib",
    "--compile",
    "--emit=dep-info",
    "-o",
    "-",
    "-",
];

// verus-boundary 350bdd2d334fdce52e7be7bb109bf9f8b24f213b86d8ea597186b9129a02c7fc Reads bounded bytes from a regular file and decodes UTF-8.
pub fn source(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::other("expected a regular input"));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(65537).read_to_end(&mut bytes)?;
    std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    Ok(bytes)
}

// verus-boundary 8417e21696b3ad9680c71d86f762055b2896b740e24ca6c69d5f80b26a4fb535 Observes the regular destination and distinguishes missing files from I/O errors.
pub fn installed(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
        Ok(meta) if meta.is_file() => {
            let mut bytes = Vec::new();
            File::open(path)?.take(131073).read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        }
        Ok(_) => Err(io::Error::other("refusing a non-regular SKILL.md")),
    }
}

// verus-boundary cac89e111ba97c711359d0c47723dd2ff364209a25c6ab221e046d0727a74e2e Pipes the exact policy input to Verus and waits for its status and raw stdout.
pub fn compile(program: &str, args: &[&str], input: &[u8]) -> io::Result<(bool, bool, Vec<u8>)> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let write = child.stdin.take().unwrap().write_all(input);
    let output = child.wait_with_output()?;
    write?;
    Ok((
        output.status.code().is_some(),
        output.status.success(),
        output.stdout,
    ))
}

// verus-boundary 4df1707326cd8eabde2d4b82828de5196fef536408d8b68b75a5bdf261829c3e Creates a private sibling, flushes its bytes and atomically renames it via the OS.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_file_name(format!(".SKILL.md.{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = file
        .write_all(bytes)
        .and_then(|_| file.sync_all())
        .and_then(|_| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

// verus-boundary 4cfd6d8563ea1fc5723542a6131d13305e05771798b98549841a71e519f25434 Binds verified execution to the three filesystem paths and translates process and write errors.
pub fn run(
    generate: bool,
    root: &Path,
    compiler: impl FnOnce(&str, &[&str], &[u8]) -> io::Result<(bool, bool, Vec<u8>)>,
    publisher: impl FnOnce(&Path, &[u8]) -> io::Result<()>,
) -> io::Result<Report> {
    let p = source(&root.join("policy.rs"))?;
    let template = source(&root.join("SKILL.in.md"))?;
    let target = root.join("SKILL.md");
    let current = installed(&target)?;
    let mut compiler_error = None;
    let mut write_error = None;
    let report = execute(
        generate,
        &p,
        &template,
        current.as_deref(),
        |code| match compiler("verus", ARGS, code) {
            Ok((exited, success, bytes)) => accepted(super::receipt(&bytes), exited, success),
            Err(error) => {
                compiler_error = Some(error);
                false
            }
        },
        |expected| match publisher(&target, expected) {
            Ok(()) => true,
            Err(error) => {
                write_error = Some(error);
                false
            }
        },
    );
    match compiler_error.or(write_error) {
        Some(error) => Err(error),
        None => Ok(report),
    }
}

// verus-boundary 4ef852c32f1c368eda830441e0a7ad38e43fb1c838c6f6203d1a0e067fa900c9 Reads native arguments and emits protocol messages and exit status.
pub fn entry(mut args: impl Iterator<Item = OsString>) -> u8 {
    let result = match (args.next(), args.next(), args.next()) {
        (Some(op), dir, None) if super::version_request(op.as_bytes(), dir.is_none()) => {
            println!(
                "chrono-skills {}",
                option_env!("CARGO_PKG_VERSION").unwrap_or("unpackaged")
            );
            return 0;
        }
        (Some(op), Some(dir), None) if !dir.is_empty() => match mode(op.as_bytes()) {
            Some(generate) => Some(run(generate, Path::new(&dir), compile, replace)),
            None => None,
        },
        _ => None,
    };
    match result {
        Some(Ok(report)) => {
            let (code, message) = status(report);
            if code == 0 {
                println!("{message}");
            } else {
                eprintln!("{message}");
            }
            code
        }
        Some(Err(error)) => {
            eprintln!("chrono-skills: {error}");
            2
        }
        None => {
            eprintln!("usage: chrono-skills --version | generate|check DIRECTORY");
            2
        }
    }
}
