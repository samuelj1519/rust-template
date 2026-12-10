use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

type TestResult = Result<(), Box<dyn Error>>;

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct Fixture {
    root: PathBuf,
    parent: PathBuf,
    target: PathBuf,
}

impl Fixture {
    fn new() -> io::Result<Self> {
        let root = std::env::temp_dir().join(format!(
            "rust-template-contract-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        let root = root.canonicalize()?;
        let parent = root.join("parent with spaces");
        let target = root.join("isolated build");
        fs::create_dir(&parent)?;
        fs::create_dir(&target)?;
        fs::write(target.join("empty-git-config"), "")?;
        Ok(Self {
            root,
            parent,
            target,
        })
    }

    fn generate(&self, template: &Path, name: &str, extra_args: &[&str]) -> io::Result<Output> {
        let mut command = cargo();
        command
            .args(["generate", "--path"])
            .arg(template)
            .args(["--name", name, "--no-workspace", "--vcs", "git", "--silent"])
            .args(extra_args);
        run(&mut command, &self.parent, &self.target)
    }

    fn check(&self, project: &Path, arguments: &[&str]) -> io::Result<Output> {
        let mut command = cargo();
        command.args(arguments);
        run(&mut command, project, &self.target)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn template_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("template")
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn git_config_path(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    let Some(rest) = text.strip_prefix(r"\\?\") else {
        return path.to_path_buf();
    };
    match rest.as_bytes() {
        [drive, b':', b'\\', ..] if drive.is_ascii_alphabetic() => PathBuf::from(rest),
        _ => path.to_path_buf(),
    }
}

fn run(command: &mut Command, directory: &Path, target: &Path) -> io::Result<Output> {
    for key in [
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_BUILD_BUILD_DIR",
        "RUSTFLAGS",
        "RUSTDOCFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_ENCODED_RUSTDOCFLAGS",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
    ] {
        command.env_remove(key);
    }
    command
        .current_dir(directory)
        .env("CARGO_TARGET_DIR", target)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TERM_COLOR", "never")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            git_config_path(&target.join("empty-git-config")),
        )
        .output()
}

fn diagnostic(output: &Output) -> String {
    format!(
        "status: {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn succeeds(output: &Output) -> io::Result<()> {
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(diagnostic(output)))
    }
}

fn copy_directory(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let output = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &output)?;
        } else {
            fs::copy(entry.path(), output)?;
        }
    }
    Ok(())
}

fn write_file(root: &Path, relative: &str, contents: &str) -> io::Result<()> {
    let path = root.join(relative);
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("fixture file has no parent"))?;
    fs::create_dir_all(parent)?;
    fs::write(path, contents)
}

fn assert_no_liquid_files(root: &Path) -> io::Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_name() == ".git" || entry.file_name() == "target" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            assert_no_liquid_files(&path)?;
        } else {
            assert!(
                path.extension().is_none_or(|ext| ext != "liquid"),
                "unrendered liquid file exported: {}",
                path.display()
            );
        }
    }
    Ok(())
}

fn run_standard_checks(fixture: &Fixture, project: &Path, has_bin: bool) -> TestResult {
    for args in [
        &["fmt", "--all", "--check"][..],
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--offline",
            "--",
            "-D",
            "warnings",
        ],
        &[
            "test",
            "--workspace",
            "--doc",
            "--all-features",
            "--locked",
            "--offline",
        ],
        &[
            "deny",
            "--all-features",
            "--offline",
            "--locked",
            "check",
            "bans",
            "licenses",
            "sources",
        ],
    ] {
        succeeds(&fixture.check(project, args)?)?;
    }

    let tests = fixture.check(
        project,
        &[
            "test",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--offline",
        ],
    )?;
    succeeds(&tests)?;
    let stdout = String::from_utf8_lossy(&tests.stdout);
    for test_name in [
        "collapses_internal_whitespace_and_trims_ends",
        "already_normalized_text_stays_put",
        "blank_input_is_empty",
    ] {
        assert!(
            stdout.contains(&format!("test tests::{test_name} ... ok")),
            "{stdout}"
        );
    }
    assert!(stdout.contains("3 passed; 0 failed; 0 ignored"), "{stdout}");
    if has_bin {
        assert!(
            stdout.contains("test tests::writes_normalized_arguments_to_output_stream ... ok"),
            "{stdout}"
        );
    }
    assert!(!project.join("target").exists());
    Ok(())
}

fn package_metadata(
    fixture: &Fixture,
    project: &Path,
) -> Result<serde_json::Value, Box<dyn Error>> {
    let output = fixture.check(
        project,
        &[
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--locked",
            "--offline",
        ],
    )?;
    succeeds(&output)?;
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| io::Error::other("cargo metadata missing packages"))?;
    assert_eq!(packages.len(), 1);
    Ok(packages[0].clone())
}

#[test]
fn generated_app_passes_checks_and_runs_cli_binary() -> TestResult {
    let fixture = Fixture::new()?;
    succeeds(&fixture.generate(&template_dir(), "sample-app", &[])?)?;
    let project = fixture.parent.join("sample-app");

    assert_no_liquid_files(&project)?;
    assert!(project.join("crates/app/src/main.rs").is_file());

    let root_manifest = fs::read_to_string(project.join("Cargo.toml"))?;
    assert!(root_manifest.contains("publish = false"), "{root_manifest}");
    assert!(!root_manifest.contains("missing_docs"), "{root_manifest}");
    assert!(
        root_manifest.contains("missing_errors_doc = \"allow\""),
        "{root_manifest}"
    );
    assert!(
        root_manifest.contains("missing_panics_doc = \"allow\""),
        "{root_manifest}"
    );
    assert!(!root_manifest.contains("exclude"), "{root_manifest}");

    let readme = fs::read_to_string(project.join("README.md"))?;
    assert!(readme.contains("crates/app/src/main.rs"), "{readme}");

    let pkg = package_metadata(&fixture, &project)?;
    assert_eq!(pkg["name"], "sample-app");
    assert_eq!(pkg["license"], "MIT");
    assert_eq!(pkg["publish"], serde_json::json!([]));

    run_standard_checks(&fixture, &project, true)?;

    let cli = fixture.check(
        &project,
        &[
            "run",
            "--locked",
            "--offline",
            "--quiet",
            "--",
            "  hello \t world  ",
        ],
    )?;
    succeeds(&cli)?;
    assert_eq!(String::from_utf8_lossy(&cli.stdout), "hello world\n");
    Ok(())
}

#[test]
fn generated_lib_excludes_main_and_enables_publish_and_missing_docs() -> TestResult {
    let fixture = Fixture::new()?;
    succeeds(&fixture.generate(&template_dir(), "sample-lib", &["--lib"])?)?;
    let project = fixture.parent.join("sample-lib");

    assert_no_liquid_files(&project)?;
    assert!(!project.join("crates/app/src/main.rs").exists());

    let root_manifest = fs::read_to_string(project.join("Cargo.toml"))?;
    assert!(root_manifest.contains("publish = true"), "{root_manifest}");
    assert!(
        root_manifest.contains("missing_docs = \"warn\""),
        "{root_manifest}"
    );
    assert!(
        !root_manifest.contains("missing_errors_doc"),
        "{root_manifest}"
    );
    assert!(
        !root_manifest.contains("missing_panics_doc"),
        "{root_manifest}"
    );

    let readme = fs::read_to_string(project.join("README.md"))?;
    assert!(!readme.contains("crates/app/src/main.rs"), "{readme}");

    let pkg = package_metadata(&fixture, &project)?;
    assert_eq!(pkg["name"], "sample-lib");
    assert!(pkg["publish"].is_null(), "{pkg}");

    run_standard_checks(&fixture, &project, false)?;

    // Negative probe: missing_docs must fail strict Clippy in --lib mode.
    let lib_path = project.join("crates/app/src/lib.rs");
    let mut source = fs::read_to_string(&lib_path)?;
    source.push_str("\npub fn undocumented_probe() {}\n");
    fs::write(&lib_path, source)?;

    let rejected = fixture.check(
        &project,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--offline",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    assert!(!rejected.status.success(), "{}", diagnostic(&rejected));
    assert!(
        String::from_utf8_lossy(&rejected.stderr).contains("missing_docs"),
        "{}",
        diagnostic(&rejected)
    );
    Ok(())
}

#[test]
fn workspace_lints_are_inherited_by_member_crates() -> TestResult {
    let inherited = Fixture::new()?;
    succeeds(&inherited.generate(&template_dir(), "inherited-app", &[])?)?;
    let inherited_project = inherited.parent.join("inherited-app");

    let control = Fixture::new()?;
    succeeds(&control.generate(&template_dir(), "control-app", &[])?)?;
    let control_project = control.parent.join("control-app");

    let manifest_path = control_project.join("crates/app/Cargo.toml");
    let manifest = fs::read_to_string(&manifest_path)?;
    let unrestricted = manifest.replace("[lints]\nworkspace = true\n", "");
    assert_ne!(manifest, unrestricted);
    fs::write(&manifest_path, &unrestricted)?;

    let original = fs::read_to_string(inherited_project.join("crates/app/src/lib.rs"))?;
    for (command, probe, expected_lint) in [
        (
            "check",
            "\npub fn unsafe_probe() -> u8 { unsafe { std::ptr::read(&1_u8) } }\n",
            "unsafe_code",
        ),
        (
            "clippy",
            "\npub fn unwrap_probe(value: Option<u8>) -> u8 { value.unwrap() }\n",
            "unwrap_used",
        ),
    ] {
        let source = format!("{original}{probe}");
        for project in [&inherited_project, &control_project] {
            fs::write(project.join("crates/app/src/lib.rs"), &source)?;
        }
        let args = [
            command,
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--offline",
        ];
        succeeds(&control.check(&control_project, &args)?)?;
        let rejected = inherited.check(&inherited_project, &args)?;
        assert!(!rejected.status.success(), "{}", diagnostic(&rejected));
        assert!(
            String::from_utf8_lossy(&rejected.stderr)
                .replace('-', "_")
                .contains(expected_lint),
            "{}",
            diagnostic(&rejected)
        );
    }
    Ok(())
}

#[test]
fn generated_payload_excludes_credentials_and_maintainer_files() -> TestResult {
    let fixture = Fixture::new()?;
    let source = fixture.root.join("synthetic-template");
    copy_directory(&template_dir(), &source)?;

    let excluded_secrets = [
        ".env",
        ".aws/credentials",
        ".cargo/credentials",
        ".cargo/credentials.toml",
    ];
    for secret in excluded_secrets {
        write_file(&source, secret, "synthetic secret sentinel\n")?;
    }

    for (name, extra_args) in [("clean-app", &[][..]), ("clean-lib", &["--lib"][..])] {
        succeeds(&fixture.generate(&source, name, extra_args)?)?;
        let project = fixture.parent.join(name);

        for forbidden in [
            ".env",
            ".aws",
            ".cargo/credentials",
            ".cargo/credentials.toml",
            "cargo-generate.toml",
            ".taplo.toml",
            "typos.toml",
            "tools",
            "template",
            "CONTRIBUTING.md",
            "docs/verification.md",
        ] {
            assert!(
                !project.join(forbidden).exists(),
                "exported {forbidden} in {name}"
            );
        }

        for expected in [
            "justfile",
            "AGENTS.md",
            "docs/architecture.md",
            "docs/rust-conventions.md",
            ".github/workflows/ci.yml",
            ".github/dependabot.yml",
            ".githooks/pre-commit",
        ] {
            assert!(
                project.join(expected).is_file(),
                "missing {expected} in {name}"
            );
        }

        let readme = fs::read_to_string(project.join("README.md"))?;
        assert!(!readme.contains("cargo generate"), "{readme}");
        assert_eq!(
            fs::read(project.join(".github/workflows/ci.yml"))?,
            fs::read(template_dir().join(".github/workflows/ci.yml"))?,
            "workflow file was altered during template expansion in {name}"
        );
    }
    Ok(())
}

#[test]
fn parent_workspace_is_untouched_and_names_normalize_cleanly() -> TestResult {
    let fixture = Fixture::new()?;
    let parent_manifest = "[workspace]\nresolver = \"3\"\nmembers = []\n";
    write_file(&fixture.parent, "Cargo.toml", parent_manifest)?;

    succeeds(&fixture.generate(&template_dir(), "Another Project", &[])?)?;
    assert_eq!(
        fs::read_to_string(fixture.parent.join("Cargo.toml"))?,
        parent_manifest
    );

    let project = fixture.parent.join("another-project");
    let pkg = package_metadata(&fixture, &project)?;
    assert_eq!(pkg["name"], "another-project");

    succeeds(&fixture.check(
        &project,
        &[
            "test",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--offline",
        ],
    )?)?;
    Ok(())
}
