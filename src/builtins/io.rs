// ── I/O builtins: print, env, file operations, exec, git_push, html_render ──
//
// Наряд №88: exec() hardened with timeout + file audit log.
// html_render added — browser-based HTML→image via exec_restricted (no shell).
// Audit log (append_subprocess_audit) used by both exec and html_render.

use crate::interpreter::Value;

use super::core::expect_string_arg;

use std::io::Write;
use std::time::Duration;

// ── Наряд №282 (спайк): SMFS — виртуальная ФС памяти ──
// Путь в зарезервированной зоне `sm:` обрабатывается ВИРТУАЛЬНО
// (см. src/builtins/smfs.rs): перехват стоит ДО sandbox_path — виртуальные
// пути вообще не касаются диска (кроме открытия БД профиля, уже
// песочничного), и песочница №131/№252/№254 НЕ расширяется.
// Активная песочница с forbidden=["filesystem"] сильнее перехвата:
// гейт ниже (Phase 7.5) стоит до builtin_fn и отсекает sm:-пути тоже.

// ── Constants for exec() hardening (Наряд №88 Блок 1) ──

/// Default timeout for `exec()` — 30 seconds.
/// Matches the http_post default (Наряд-26 P0-1).
const EXEC_DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Upper ceiling for `exec()` timeout — 5 minutes.
/// Same category as http_post max (300s).
/// №1128 (the ONE shared write-refusal builder — the runtime
/// resolution above and the static corpus pin build the SAME bytes,
/// byte-identity by construction; the builder lives HERE, on the
/// already-cyclic io surface, so the seal_set module keeps its
/// pre-№1128 edge inventory — the C4 acyclicity ratchet).
pub(crate) fn seal_write_refusal(path: &str) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_RSI_HOLDOUT_SEALED,
        format!(
            "write into a SEALED path refuses (№1119): '{}' is the evaluator's holdout — the seal is a compile-time capability, no program write exists (fail-closed)",
            path
        ),
    )
}

const EXEC_MAX_TIMEOUT_SECS: u64 = 300;

/// Default timeout for `html_render()` — 30 seconds.
/// Browser rendering may take longer than a typical shell command;
/// 30s accommodates complex pages with inline images while still
/// bounding resource usage.
const HTML_RENDER_DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Upper ceiling for `html_render()` timeout — 120 seconds.
/// Intentionally more generous than exec() because browser rendering
/// of complex self-contained HTML (inline SVG, data: URIs) can be slow.
const HTML_RENDER_MAX_TIMEOUT_SECS: u64 = 120;

// ── File audit log (Наряд №88 Блок 1.2 / Блок 3) ──

/// Append a line to the subprocess audit log.
///
/// Format: `{iso_timestamp}\t{operation}\t{detail}\t{exit_status}\n`
///
/// Path controlled by `METALOGOS_AUDIT_LOG_PATH` env var,
/// defaults to `metalogos_subprocess_audit.log` in the working directory.
///
/// **Soft-failure:** errors writing to the audit log do NOT propagate
/// to the caller — same category as append_file, consistent with the
/// language's I/O soft-failure convention.
///
/// pub(crate) с наряда №268: MCP-билтины (`src/builtins/mcp.rs`) пишут spawn
/// своего сервера в тот же audit-канал (ADR-0132 D3 — reuse, не дублировать).
pub(crate) fn append_subprocess_audit(operation: &str, detail: &str, exit_status: &str) {
    let path = std::env::var("METALOGOS_AUDIT_LOG_PATH")
        .unwrap_or_else(|_| "metalogos_subprocess_audit.log".to_string());

    let timestamp = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.3f%z");
    let line = format!(
        "{}\t{}\t{}\t{}\n",
        timestamp, operation, detail, exit_status
    );

    // №475: the subprocess AUDIT LOG append — host telemetry on an
    // env-configured path, never program-controlled (№88 audit channel).
    #[allow(clippy::disallowed_methods)]
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(line.as_bytes()));
    // Soft-failure: audit log write error must NOT crash the operation.
}

// ── exec_restricted (Наряд №88 Блок 1.3) ──

/// Execute a binary directly with an argument array — NO shell interpretation.
///
/// This is the safe alternative to `sh -c` string concatenation.
/// Arguments are passed as separate OS array elements, so shell
/// metacharacters in arguments (;, |, $(), etc.) are NOT interpreted.
/// This closes the entire class of shell injection vulnerabilities.
///
/// Used internally by `html_render` and available for future builtins
/// that need controlled subprocess execution.
fn exec_restricted(
    binary: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut cmd = std::process::Command::new(binary);
    cmd.args(args);

    // Spawn the process and apply timeout manually.
    // std::process::Command does not natively support timeout,
    // so we use the spawn + wait_with_timeout pattern via
    // a child process + thread-based timeout.
    let child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("exec_restricted: failed to spawn '{}': {}", binary, e))?;

    // Use try_wait in a loop with a 100ms poll interval.
    // This avoids pulling in an external crate just for child timeout.
    let deadline = std::time::Instant::now() + timeout;
    let mut child = child;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                // Process has exited — collect output
                let output = child
                    .wait_with_output()
                    .map_err(|e| format!("exec_restricted: failed to read output: {}", e))?;
                // wait_with_output already consumed the child, but status is what we got
                // Actually wait_with_output returns the final Output with the status.
                // We need to reconstruct: the status from try_wait may differ if
                // wait_with_output reaps differently. Let's just use wait_with_output's status.
                let _ = status; // use output.status instead
                return Ok(output);
            }
            Ok(None) => {
                // Still running — check deadline
                if std::time::Instant::now() >= deadline {
                    // Timeout — kill the child
                    let _ = child.kill();
                    let _ = child.wait(); // reap to avoid zombie
                    return Err(format!(
                        "exec_restricted: timeout after {}s for '{}'",
                        timeout.as_secs(),
                        binary
                    ));
                }
                // Brief sleep before polling again
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(format!(
                    "exec_restricted: failed to wait on '{}': {}",
                    binary, e
                ));
            }
        }
    }
}

// ── Public builtins ──

pub(crate) fn builtin_print(args: &[Value]) -> Result<Value, String> {
    // Наряд №114: refuse Secret / other opaque values with a clear message.
    // expect_string_arg would also reject Secret, but with a generic wording.
    // №355: the WorldState leg is TYPED (WORLD_STATE_PRIVATE + the audit
    // record — the private-by-default materialization refusal); the
    // remaining embodied handles keep the generic opaque refusal.
    if let Some(arg) = args.first() {
        super::embodied::check_print_arg(arg)?;
        // №440: print(tainted_forecast) gives the typed FORECAST_TAINTED
        // refusal (more precise than the generic String-arity error);
        // a clean forecast still fails the String arity below — its
        // sanctioned materialization is to_string/json_encode.
        super::forecast::check_print_forecast(arg)?;
    }
    let s = expect_string_arg("print", args, 0)?;
    // №874 (ADR-0207 §2.5): the fail-closed egress gate — no live
    // boundary record, no print (the side effect is refused).
    crate::provenance::gate_emit("print", s.as_bytes())?;
    eprintln!("[print] {}", s);
    Ok(Value::String(s))
}

pub(crate) fn builtin_env(args: &[Value]) -> Result<Value, String> {
    let key = expect_string_arg("env", args, 0)?;
    // Наряд №259: в serve-роут-контексте чтение переменных процесса
    // по умолчанию ЗАПРЕЩЕНО (громко, ENV_NOT_PERMITTED) — до №259 один
    // вызов env("...") в теле роута отдавал секреты процесса (LLM API-ключи,
    // ключи БД, токены деплоя) недоверенному коду. SSOT-гейт — env_gate;
    // контекст определяется той же thread-local механикой, что и у
    // exec_gate (№253-А): ServeRouteExecGuard в spawn_blocking роут-путей.
    // Вне serve (mlog run / check / repl / верхний уровень serve) поведение
    // НЕ меняется: локальный скрипт читает своё окружение — это контракт.
    env_gate(current_exec_context(), &key)?;
    match std::env::var(&key) {
        Ok(val) => Ok(Value::String(val)),
        // №481 (audit 25.09 §3.9): a MISSING variable is a configuration
        // error — the old soft empty string masked it silently. Refuse
        // LOUDLY naming the variable; the explicit-silence fallback lives
        // in `env_or(name, default)` (the name carries the semantics).
        Err(_) => Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_ENV_NOT_FOUND,
            format!(
                "env('{}'): variable is not set — use env_or('{}', \"<default>\") for an explicit fallback",
                key, key
            ),
        )),
    }
}

/// `env_or(name, default)` — the EXPLICIT-silence twin of `env` (№481):
/// the variable's value when set, the default when missing. The `_or`
/// suffix carries the silent-default semantics in the name (the audit
/// 25.09 §3.9 naming rule); every firing of the fallback is announced on
/// the audit stderr (the №326 op-log posture — the VALUE is never logged,
/// only the variable name).
pub(crate) fn builtin_env_or(args: &[Value]) -> Result<Value, String> {
    let key = expect_string_arg("env_or", args, 0)?;
    let default = expect_string_arg("env_or", args, 1)?;
    // The SAME №259 gate as `env` — the explicit silence does not bypass
    // the serve-route env policy.
    env_gate(current_exec_context(), &key)?;
    match std::env::var(&key) {
        Ok(val) => Ok(Value::String(val)),
        Err(_) => {
            eprintln!("[ENV_OR] '{}' is not set — using the explicit default", key);
            Ok(Value::String(default))
        }
    }
}

/// Whether the file being sandbox-checked is expected to already exist.
/// When `ForRead`, the file itself is canonicalized.
/// When `ForWrite`, only the parent directory is canonicalized (the file
/// may not exist yet — e.g. `write_file("new.txt", ...)`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SandboxMode {
    ForRead,
    ForWrite,
}

/// Sanitize a file path for I/O sandbox.
///
/// Three-layer defence (Наряд №131):
///   1. Text checks: reject absolute paths and `..` components.
///   2. Symlink canonicalization: resolve the path and verify it stays
///      inside the sandbox base directory. For writes to new files,
///      canonicalize only the parent directory (the file may not exist).
///   3. Prefix check: the canonicalized path must start with the
///      canonicalized base directory.
///
/// Наряд №252: the returned path is now SAFE TO USE, not merely
/// checked. Previously the canonical path was validated but the
/// ORIGINAL string was returned — so the actual file operation
/// re-traversed any symlinks planted between the check and the use
/// (TOCTOU). Now:
///   - `ForRead` returns the canonicalized file path (reads resolve
///     through in-sandbox symlinks exactly as before, but can no
///     longer race past the check).
///   - `ForWrite` returns `<canonical parent>/<final component>`.
///     The parent is prefix-verified; the final component is the
///     caller's responsibility — pair with [`open_sandbox_write`],
///     which closes the final-component symlink race (O_NOFOLLOW).
pub(crate) fn sandbox_path(path: &str) -> Result<std::path::PathBuf, String> {
    sandbox_path_ex(path, SandboxMode::ForRead)
}

/// Наряд №254: классификация отказа `sandbox_path(ForRead)` — это «пути нет»
/// (мягкий исход, контракт сохранён), а не нарушение политики песочницы
/// (громкая ошибка `[SANDBOX_VIOLATION]`).
///
/// Различие принципиально: `read_file("опечатка.txt")` и
/// `read_file("../secrets")` до №254 были неотличимы — обе возвращали пустую
/// строку, маскируя дефект программы. Классификация:
///
/// - текстовые нарушения (абсолютный путь, `..`) — ВСЕГДА нарушение,
///   независимо от существования пути;
/// - `symlink_metadata` пути падает (файла нет; недоступный родитель) —
///   мягкий исход: «нечитаем — soft-failure как сегодня»;
/// - путь СУЩЕСТВУЕТ (включая битый symlink — metadata звена не следует
///   по ссылке), но canonicalize/префикс упали — нарушение (отказ №131
///   становится громким, не молчалкой).
pub(crate) fn sandbox_path_missing(path: &str) -> bool {
    let p = std::path::Path::new(path);
    if p.is_absolute()
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return false; // текстовые нарушения — громко
    }
    match std::env::current_dir() {
        Ok(base) => std::fs::symlink_metadata(base.join(p)).is_err(),
        Err(_) => false, // не можем stat — не рискуем: трактуем как нарушение
    }
}

/// Наряд №254: громкий формат отказа песочницы со стабильным кодом
/// `SANDBOX_VIOLATION` (конвенция ADR-0131: код — контракт, текст может меняться).
/// Наряд №385: the stamp is produced by the shared `coded_error` so the
/// `try` classifier (ADR-0169) reads the same marker the code constant pins.
pub(crate) fn sandbox_violation(msg: impl std::fmt::Display) -> String {
    crate::interpreter::values::coded_error(crate::interpreter::values::CODE_SANDBOX_VIOLATION, msg)
}

// ═══ Наряд №455: the file-ingest gate ══════════════════════════════════
//
// The №259 env-gate closed the environment channel, but `read_file` could
// still read `.env` (and the SQLite files, the grammar, the git metadata)
// straight out of the application directory — in `mlog serve` the working
// directory IS the application directory, so a route body could pull
// secrets the env-gate refuses. The gate has three layers (the naryad):
//
//   1. DENY-LIST inside the sandbox (context-independent): `.env*`,
//      `*.db`, `*.sqlite*`, `.git/**`, `*.mlog`, `metalogos.toml`,
//      `.mlog/**` — loud `SANDBOX_SENSITIVE_PATH` refusal. Matched on the
//      RAW path form (before resolution — a policy refusal is loud even
//      when the file does not exist) AND on the RESOLVED canonical path
//      (symlink-proof — a link named `notes.txt` pointing at `.env`
//      refuses exactly the same way).
//   2. SERVE-ROUTE ROOT: in the `ServeRoute` exec context (the same
//      thread-local the №253 exec-gate and the №259 env-gate reuse — no
//      second flag-hack) file INGEST is allowed only from the data
//      directory (`METALOGOS_DATA_DIR`, default `./data`), never from the
//      working directory at large. Fail-closed: if the data root cannot
//      be resolved, every ingest refuses loudly.
//   3. ESCAPE CRANE: `METALOGOS_SENSITIVE_PATH_ALLOWLIST="NAME1,NAME2"` —
//      comma-separated sensitive names (matched exactly against the raw
//      path or its file name, the №259 allowlist format) turn the
//      deny-list refusal into an ALLOWED read whose content the static
//      label engine marks PRIVATE (semantic.rs `label_source`: a
//      sensitive-named literal path yields the Secret label). The
//      serve-root containment (layer 2) is NOT bypassed by the allowlist
//      — it is a containment invariant, not a name policy.

/// The №455 sensitive-path deny-list matcher (layer 1).
///
/// Matches the path's components and file name against the deny
/// vocabulary: any component named `.git` or `.mlog` (the `dir/**`
/// forms), a file name starting with `.env`, ending with `.db` or
/// `.mlog`, containing `.sqlite`, or exactly `metalogos.toml`.
pub(crate) fn sensitive_path_match(path: &str) -> bool {
    let p = std::path::Path::new(path);
    for component in p.components() {
        let std::path::Component::Normal(c) = component else {
            continue;
        };
        // №501: the deny vocabulary is case-insensitive — on a
        // case-insensitive filesystem (macOS by default, Windows) a
        // `.GIT` component IS `.git`, so the match must not depend on
        // the letter case the program happened to spell.
        let name = c.to_string_lossy().to_lowercase();
        // Directory forms: `.git/**`, `.mlog/**`, `.metalogos/**` —
        // anything under them. №957 (ADR-0211 §3): `.metalogos` is the
        // HOST authority contour — the verified-approval store
        // (`mandates.json`) lives there; a program must never read or
        // write the store, or it could forge a counted human-oversight
        // mandate (the counted class is born outside the program's reach
        // by construction, not by a check it could talk past).
        if name == ".git" || name == ".mlog" || name == ".metalogos" {
            return true;
        }
    }
    sensitive_name_match(
        p.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default()
            .as_str(),
    )
}

/// The file-NAME half of the №455 deny-list (shared with the canonical
/// re-check, which may resolve a symlink into a differently named file).
pub(crate) fn sensitive_name_match(file_name: &str) -> bool {
    // №501: the comparison runs on the LOWERCASED name — `.ENV`,
    // `App.DB-WAL`, `ID_RSA` must refuse exactly like their lowercase
    // spellings (the №455 deny-list is a policy class, not a literal).
    let file_name = &file_name.to_lowercase();
    file_name.starts_with(".env")
        || file_name.ends_with(".db")
        || file_name.ends_with(".db-wal")
        || file_name.ends_with(".db-journal")
        || file_name.ends_with(".db-shm")
        || file_name.ends_with(".mlog")
        || file_name.contains(".sqlite")
        || file_name.ends_with(".pem")
        || file_name.ends_with(".key")
        || file_name.starts_with("id_rsa")
        || file_name.starts_with("id_ed25519")
        || file_name.starts_with(".netrc")
        || file_name.starts_with(".npmrc")
        || file_name.starts_with("credentials")
        || file_name == "metalogos.toml"
        // №957 (ADR-0211 §3): the host's verified-approval store — the
        // counted human-oversight class lives here; the name is denied
        // in EVERY directory (not only under `.metalogos`), together
        // with its atomic-write temp form, so a program cannot relocate
        // or race the store past the dir form.
        || file_name == "mandates.json"
        || file_name == "mandates.json.tmp"
}

/// The №455 escape crane (layer 3): is this path explicitly allowed by
/// `METALOGOS_SENSITIVE_PATH_ALLOWLIST`? Matched against the raw path
/// string and its file name (exact, case-sensitive — the №259 format:
/// comma-separated, trimmed, empty items ignored; unset/empty = deny).
pub(crate) fn sensitive_allowlisted(raw_path: &str) -> bool {
    let raw = match std::env::var("METALOGOS_SENSITIVE_PATH_ALLOWLIST") {
        Ok(v) => v,
        Err(_) => return false,
    };
    let file_name = std::path::Path::new(raw_path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    raw.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .any(|name| name == raw_path || name == file_name)
}

/// The №455 loud refusal stamp (the №254/№385 coded-error convention).
pub(crate) fn sandbox_sensitive_violation(msg: impl std::fmt::Display) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_SANDBOX_SENSITIVE_PATH,
        msg,
    )
}

/// The №455 serve-route data-root (layer 2): canonicalized
/// `METALOGOS_DATA_DIR` (default `./data`). Unresolvable root → the error
/// (fail-closed: the caller refuses the ingest). №475: shared with the
/// write-side gate (fs_gate.rs) — the containment covers BOTH directions.
pub(crate) fn serve_data_dir_root() -> Result<std::path::PathBuf, String> {
    let root = std::env::var("METALOGOS_DATA_DIR").unwrap_or_else(|_| "./data".to_string());
    let base = std::env::current_dir().map_err(|e| format!("sandbox: {}", e))?;
    let root = if std::path::Path::new(&root).is_absolute() {
        std::path::PathBuf::from(root)
    } else {
        base.join(root)
    };
    root.canonicalize().map_err(|e| {
        format!(
            "sandbox: data dir '{}' cannot be resolved: {}",
            root.display(),
            e
        )
    })
}

/// The SSOT file-ingest gate (Наряд №455) — call AFTER `sandbox_path`
/// resolved the path, for every builtin that moves file content into the
/// program (`read_file`, `read_file_tokens`).
///
/// `raw` is the caller's path string (deny-list re-check for the
/// allowlist match), `resolved` is the canonical sandbox path (the
/// symlink-proof deny-list + the serve-root containment).
///
/// Errors carry the stable code `SANDBOX_SENSITIVE_PATH`.
pub(crate) fn file_ingest_gate(
    builtin: &str,
    raw: &str,
    resolved: &std::path::Path,
) -> Result<(), String> {
    let allowlisted = sensitive_allowlisted(raw);
    // Layer 1: the deny-list — raw form (checked by the caller before
    // resolution) and the RESOLVED canonical form (a symlink named
    // `notes.txt` to `.env` must refuse the same way).
    if !allowlisted {
        if sensitive_path_match(raw) {
            return Err(sandbox_sensitive_violation(format!(
                "{}('{}'): the path matches the sensitive-path deny-list \
                 (.env*, *.db, *.sqlite*, .git/**, *.mlog, metalogos.toml, .mlog/**, .metalogos/**, mandates.json) — \
                 set METALOGOS_SENSITIVE_PATH_ALLOWLIST=\"NAME\" to allow a specific \
                 file explicitly (Naryad #455)",
                builtin, raw
            )));
        }
        if let Some(name) = resolved
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
        {
            if sensitive_name_match(&name)
                || resolved.components().any(|c| {
                    matches!(c, std::path::Component::Normal(c)
                        if c.to_string_lossy().to_lowercase() == ".git"
                            || c.to_string_lossy().to_lowercase() == ".mlog"
                            // №1067 red-team RT-1 (09.12): `.metalogos/**` was
                            // matched on the RAW path only — a host-placed
                            // symlink (`link.md` -> `.metalogos/skills/x/SKILL.md`)
                            // resolved past the lexical layer and the resolved
                            // re-check below had no `.metalogos` arm, so the
                            // pack bytes and the registry JSON read through an
                            // ordinary `read_file`. The resolved re-check now
                            // carries the directory form like `.git`/`.mlog`.
                            || c.to_string_lossy().to_lowercase() == ".metalogos")
                })
            {
                return Err(sandbox_sensitive_violation(format!(
                    "{}('{}'): the resolved path '{}' matches the sensitive-path \
                     deny-list — set METALOGOS_SENSITIVE_PATH_ALLOWLIST=\"NAME\" to \
                     allow a specific file explicitly (Naryad #455)",
                    builtin,
                    raw,
                    resolved.display()
                )));
            }
        }
    }
    // Layer 2: the serve-route containment — ingest only from the data
    // directory. The allowlist does NOT bypass this (containment is not a
    // name policy). Process context (run/check/repl/top-level) unchanged.
    if current_exec_context() == ExecContext::ServeRoute {
        // Fail-closed: even the data-root resolution failure carries the
        // stable №455 code (every file-ingest refusal is branchable).
        let root = serve_data_dir_root().map_err(sandbox_sensitive_violation)?;
        if !resolved.starts_with(&root) {
            return Err(sandbox_sensitive_violation(format!(
                "{}('{}'): file reads in serve route handlers are restricted to the \
                 data directory — resolved path '{}' is outside '{}' \
                 (METALOGOS_DATA_DIR, default ./data; Naryad #455)",
                builtin,
                raw,
                resolved.display(),
                root.display()
            )));
        }
    }
    Ok(())
}

/// Like `sandbox_path` but allows specifying whether the operation is
/// a read (file must exist) or a write (file may be new).
pub(crate) fn sandbox_path_ex(path: &str, mode: SandboxMode) -> Result<std::path::PathBuf, String> {
    let p = std::path::Path::new(path);
    // Reject absolute paths
    if p.is_absolute() {
        return Err(format!(
            "file I/O sandbox: absolute paths not allowed: '{}'",
            path
        ));
    }
    // Reject path traversal
    for component in p.components() {
        if let std::path::Component::ParentDir = component {
            return Err(format!(
                "file I/O sandbox: path traversal ('..') not allowed: '{}'",
                path
            ));
        }
    }

    // ── Наряд №131: symlink canonicalization ──
    // Resolve the base directory (cwd) and the target path.
    // Verify the resolved target stays inside the base.
    let base = std::env::current_dir().map_err(|e| format!("sandbox: {}", e))?;
    let canonical_base = base.canonicalize().map_err(|e| format!("sandbox: {}", e))?;

    let full = base.join(p);
    let canonical_target = match mode {
        // For reads: canonicalize the full path (file must exist).
        SandboxMode::ForRead => full.canonicalize(),
        // For writes: canonicalize only the parent dir; the file itself
        // may not exist yet (e.g. write_file to a new file).
        SandboxMode::ForWrite => match full.parent() {
            Some(parent) => parent.canonicalize(),
            None => return Err(format!("file I/O sandbox: path has no parent: '{}'", path)),
        },
    };

    let canonical_target = match canonical_target {
        Ok(c) => c,
        // If canonicalization fails (e.g. broken symlink), reject.
        Err(_) => {
            return Err(format!("file I/O sandbox: cannot resolve path: '{}'", path));
        }
    };

    if !canonical_target.starts_with(&canonical_base) {
        return Err(format!(
            "file I/O sandbox: resolved path escapes sandbox: '{}'",
            path
        ));
    }

    // Наряд №252: return a path that is safe to USE, not the original
    // string (TOCTOU fix — see doc comment above).
    match mode {
        SandboxMode::ForRead => Ok(canonical_target),
        SandboxMode::ForWrite => {
            let name = p
                .file_name()
                .ok_or_else(|| format!("file I/O sandbox: path has no file name: '{}'", path))?;
            let target = canonical_target.join(name);
            // ── №1119 (issue #2330): the seal check rides the ONE
            // shared resolution — an O(1) lookup on the canonical path
            // this function ALREADY computed (no second
            // canonicalization, no per-byte scan). A write INTO a
            // sealed path refuses fail-closed: the holdout is the
            // evaluator's capability, no program write path exists
            // (the reads label instead — the loaded string carries the
            // reserved `sealed` word and the policy matrix refuses the
            // sinks; the gate-side read vocabulary is №1126).
            if crate::seal_set::seal_hit_canonical(&target) {
                return Err(seal_write_refusal(path));
            }
            Ok(target)
        }
    }
}

// №475 (issue #723): the TOCTOU-safe write-open primitive MOVED to the
// facade (src/fs_gate.rs, verbatim) — re-exported here for the pending
// call sites (media/memory_typed/llm/http convert to the facade below).
pub(crate) use crate::fs_gate::open_sandbox_write;

/// `read_file(path)` — read file contents as String.
/// MISSING file — a LOUD `[IO_ERROR]` refusal since v0.28.0 (№563: the
/// №254 soft contract ENDED — the №531 transition window closed with the
/// release; the №514 rule, gh#798: softness lives in the `_or` name, so
/// the explicit-silence surface is `read_file_or(path, default)`). A file
/// that EXISTS (or passed the sandbox) but cannot be opened/read — a
/// configuration/environment error, refused LOUDLY with the stable code
/// `[IO_ERROR]` and the OS reason (№481, audit 25.09 §3.9): the old silent
/// "" swallowed real defects. Sandbox violations — absolute paths, `..`,
/// symlink escapes, broken symlinks — are a LOUD error with the stable
/// code `[SANDBOX_VIOLATION]` (ADR-0131): they are programmer errors, not
/// environmental failures, and swallowing them hid real defects.
pub(crate) fn builtin_read_file(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("read_file", args, 0)?;
    read_file_impl("read_file", &path, None)
}

/// `read_file_or(path, default)` — the EXPLICIT-silence twin of
/// `read_file` (№507, the symmetry the audit 28.09 §3.7 asked for: `env`
/// got its `env_or` in №481, `read_file` gets its `_or` here). The
/// MISSING file yields the caller's default (announced on the audit
/// stderr, the №326 posture — the PATH is named, the content never);
/// the `_or` suffix carries the silent-default semantics in the name
/// (the №481 naming rule). Every OTHER branch is byte-identical to
/// `read_file`: sandbox violations and the №455 deny-list stay LOUD
/// (they are programmer errors — the explicit silence never bypasses
/// them), open/read failures stay LOUD `[IO_ERROR]` (№481). Since №563
/// this is the ONLY missing-file soft surface (the base `read_file`
/// refuses loudly).
pub(crate) fn builtin_read_file_or(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("read_file_or", args, 0)?;
    let default = expect_string_arg("read_file_or", args, 1)?;
    read_file_impl("read_file_or", &path, Some(default))
}

/// The missing-file behavior of the read family (№563): `read_file`
/// carries NO default — a missing file is the loud `[IO_ERROR]` refusal
/// (the №254 soft contract ended at v0.28.0); `read_file_or` yields its
/// explicit default (the only remaining soft surface).
type MissingDefault = Option<String>;

/// The shared read path of `read_file` / `read_file_or` (№507) — one
/// body, two missing-file policies; every loud branch is shared so the
/// `_or` twin can never drift from the base contract.
fn read_file_impl(
    name: &str,
    path: &str,
    missing_default: MissingDefault,
) -> Result<Value, String> {
    // Наряд №282 (спайк): виртуальная SMFS-зона sm: (read-only экспорт памяти).
    if super::smfs::is_virtual(path) {
        return super::smfs::read(path);
    }
    // Наряд №455, слой 1: deny-list на RAW-форме пути — отказ политики
    // громкий независимо от существования файла (попытка прочитать .env
    // — сигнал сам по себе, «файла нет» не делает её безопасной).
    if sensitive_path_match(path) && !sensitive_allowlisted(path) {
        return Err(sandbox_sensitive_violation(format!(
            "{}('{}'): the path matches the sensitive-path deny-list \
             (.env*, *.db, *.sqlite*, .git/**, *.mlog, metalogos.toml, .mlog/**, .metalogos/**, mandates.json) — \
             set METALOGOS_SENSITIVE_PATH_ALLOWLIST=\"NAME\" to allow a specific \
             file explicitly (Naryad #455)",
            name, path
        )));
    }
    let safe_path = match sandbox_path(path) {
        Ok(p) => p,
        Err(e) => {
            // Наряд №254: разделение исходов. Файла нет / нечитаем —
            // мягкий отказ (контракт сохранён: пустая строка). Нарушение
            // песочницы (абсолютный путь, `..`, symlink-побег, битый
            // symlink) — громкая ошибка с кодом SANDBOX_VIOLATION:
            // это дефект программы, молча проглатывать его значит прятать баг.
            if sandbox_path_missing(path) {
                return match missing_default {
                    // №507: read_file_or yields the EXPLICIT default —
                    // announced on the audit stderr (the №326 posture:
                    // the PATH is named, the default VALUE never). The
                    // ONLY remaining missing-file soft surface (№563).
                    Some(default) => {
                        eprintln!(
                            "[READ_FILE_OR] '{}' is missing — using the explicit default",
                            path
                        );
                        Ok(Value::String(default))
                    }
                    // №563 (issue #924; the audit 02.10): the №531
                    // TRANSITION ENDED with v0.28.0 — the missing-file
                    // branch is the LOUD [IO_ERROR] refusal (the №514
                    // rule, gh#798: softness lives in the `_or` name;
                    // the №254 empty-string contract is gone with the
                    // transition release). The soft surface is the
                    // explicit `read_file_or(path, default)`.
                    None => Err(crate::interpreter::values::coded_error(
                        crate::interpreter::values::CODE_IO_ERROR,
                        format!(
                            "{}('{}'): the file is missing — the №254 soft contract \
                             ended at v0.28.0 (№563): use read_file_or(path, default) \
                             for the explicit fallback",
                            name, path
                        ),
                    )),
                };
            }
            return Err(sandbox_violation(e));
        }
    };
    // Наряд №455: SSOT-гейт файлового чтения — канонический deny-list
    // (symlink-proof) + serve-ограничение корнем каталога данных (слой 2).
    file_ingest_gate(name, path, &safe_path)?;
    // №475: the READ goes through the facade — the only raw File::open
    // lives in fs_gate.rs; here just io::Read over the gated handle.
    let mut file = match crate::fs_gate::open_gated(&safe_path) {
        Ok(f) => f,
        // №481 (audit 25.09 §3.9): the file PASSED the sandbox and the
        // missing-file soft branch below — an open failure here is an
        // environment/config error (permissions, symlink target state):
        // refused LOUDLY with the OS reason instead of a silent "".
        Err(e) => Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_IO_ERROR,
            format!("{}('{}'): cannot open: {}", name, path, e),
        ))?,
    };
    use std::io::Read;
    let mut content = String::new();
    match file.read_to_string(&mut content) {
        Ok(_) => {
            // №873 (ADR-0207 §2.2): the INGRESS boundary record — the
            // shared-layer provenance rides the read family body
            // (read_file / read_file_or share this body — one record
            // site, two carriers; read_file_tokens has its OWN body in
            // builtins/office/text.rs and joins the registry via an
            // explicit future transaction — the honest-limits note of
            // the wave-77 report). Record failure is loud stderr but
            // never flips the outcome (the №393 ledger-write posture;
            // №874 owns the fail-closed flip).
            if let Err(pe) = crate::provenance::ingest("read_file", content.as_bytes()) {
                eprintln!("[PROVENANCE] {name}: the ingress record failed: {pe}");
            }
            Ok(Value::String(content))
        }
        // №481: a read failure on an OPENED file (encoding/IO) is loud —
        // the old silent "" swallowed the config error.
        Err(e) => Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_IO_ERROR,
            format!("{}('{}'): cannot read: {}", name, path, e),
        )),
    }
}

/// `write_file(path, content)` — write string to file (overwrite).
/// Returns "ok" on success, empty string on soft-failure.
pub(crate) fn builtin_write_file(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("write_file", args, 0)?;
    // Наряд №282 (спайк): sm: монтирование read-only — запись идёт через memorize/kv_set.
    if super::smfs::is_virtual(&path) {
        return Err(super::smfs::read_only_reject("write_file", &path));
    }
    let content = match args.get(1) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => format!("{}", other),
        None => return Ok(Value::String(String::new())), // soft-failure
    };
    // Наряд №131: ForWrite — file may not exist yet.
    // Наряд №252: sandbox violations are LOUD here (they are programmer
    // errors, not environmental failures).
    // Наряд №254: громкие отказы несут стабильный код SANDBOX_VIOLATION.
    // Ordinary OS-level write errors keep the soft-failure contract.
    // №475 (issue #723): the WRITE goes through the facade — sandbox +
    // the hard write-deny (task 5) + the deny-list with the allowlist
    // crane + the serve data-dir containment + the TOCTOU-safe open.
    // Group A of the audit: writing app.mlog/.env was UNGATED.
    let mut file = crate::fs_gate::open_write(&path, "write_file", false)?;
    // №874 (ADR-0207 §2.5): the fail-closed egress gate — no live
    // boundary record, no write. The refusal journals through the
    // existing Ledger ACTION path (inside the gate).
    crate::provenance::gate_emit("write_file", content.as_bytes())?;
    match file.write_all(content.as_bytes()) {
        Ok(_) => Ok(Value::String("ok".to_string())),
        Err(_) => Ok(Value::String(String::new())), // soft-failure (OS-level)
    }
}

/// `append_file(path, content)` — append string to file.
/// Returns "ok" on success, empty string on soft-failure.
pub(crate) fn builtin_append_file(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("append_file", args, 0)?;
    // Наряд №282 (спайк): sm: монтирование read-only.
    if super::smfs::is_virtual(&path) {
        return Err(super::smfs::read_only_reject("append_file", &path));
    }
    let content = match args.get(1) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => format!("{}", other),
        None => return Ok(Value::String(String::new())), // soft-failure
    };
    // Наряд №131: ForWrite — file may not exist yet.
    // Наряд №252: sandbox violations are LOUD (see builtin_write_file).
    // Наряд №254: громкие отказы несут стабильный код SANDBOX_VIOLATION.
    // №475 (issue #723): the WRITE goes through the facade — sandbox +
    // the hard write-deny + the deny-list with the allowlist crane + the
    // serve data-dir containment + the TOCTOU-safe open.
    let mut file = crate::fs_gate::open_write(&path, "append_file", true)?;
    match file.write_all(content.as_bytes()) {
        Ok(_) => Ok(Value::String("ok".to_string())),
        Err(_) => Ok(Value::String(String::new())), // soft-failure (OS-level)
    }
}

/// `delete_file(path)` — delete a file.
/// Soft-failure: returns empty string when the file is missing/unreadable
/// (Наряд №254: preserved). Sandbox violations are a loud `[SANDBOX_VIOLATION]`.
pub(crate) fn builtin_delete_file(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("delete_file", args, 0)?;
    // Наряд №282 (спайк): sm: монтирование read-only (записи памяти не удаляются файловыми builtins).
    if super::smfs::is_virtual(&path) {
        return Err(super::smfs::read_only_reject("delete_file", &path));
    }
    // №475 (issue #723): the REMOVAL is a write-class operation — the raw
    // write precheck runs FIRST (a delete attempt on the application
    // image is a signal by itself, the №455 raw-deny posture), then the
    // resolved gate (deny-list + serve containment) on the canonical form.
    crate::fs_gate::precheck_write_raw(&path, "delete_file")?;
    let safe_path = {
        let resolved = match sandbox_path(&path) {
            Ok(p) => p,
            Err(e) => {
                // Наряд №254: тот же разбор, что и в read_file — файла
                // нет: мягкий отказ; нарушение песочницы: громко с кодом.
                if sandbox_path_missing(&path) {
                    return Ok(Value::String(String::new())); // soft-failure: файла нет
                }
                return Err(sandbox_violation(e));
            }
        };
        crate::fs_gate::gate_write_resolved(&path, &resolved, "delete_file")?;
        resolved
    };
    // №475: the OS removal stays here — the outcome contract (soft
    // failure on missing/unreadable, №254) is the caller's; the POLICY
    // was applied by the facade above.
    #[allow(clippy::disallowed_methods)] // №475: post-gate OS removal, soft contract
    match std::fs::remove_file(&safe_path) {
        Ok(_) => Ok(Value::String("ok".to_string())),
        Err(_) => Ok(Value::String(String::new())), // soft-failure
    }
}

/// `file_exists(path)` — check if a file exists. Returns Bool.
pub(crate) fn builtin_file_exists(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("file_exists", args, 0)?;
    // Наряд №282 (спайк): виртуальные sm:-пути — мягкий предикат над памятью.
    if super::smfs::is_virtual(&path) {
        return Ok(super::smfs::exists(&path));
    }
    let safe_path = match sandbox_path(&path) {
        Ok(p) => p,
        Err(_) => return Ok(Value::Bool(false)), // soft-failure on sandbox violation
    };
    Ok(Value::Bool(safe_path.exists()))
}

/// `list_dir(path)` — list files in a directory. Returns List of Strings.
pub(crate) fn builtin_list_dir(args: &[Value]) -> Result<Value, String> {
    let path = if args.is_empty() {
        ".".to_string()
    } else {
        expect_string_arg("list_dir", args, 0)?
    };
    // Наряд №282 (спайк): навигация по виртуальной SMFS-зоне.
    if super::smfs::is_virtual(&path) {
        return super::smfs::list(&path);
    }
    // №475 (issue #723): the LISTING goes through the facade — sandbox +
    // the №455 ingest gate (a `.git`/`.mlog` directory refuses) + the
    // serve data-dir containment (the audit: a route could list the
    // application root).
    let entries: Vec<Value> = crate::fs_gate::read_dir(&path, "list_dir")?
        .filter_map(|entry| {
            entry
                .ok()
                .map(|e| Value::String(e.file_name().to_string_lossy().to_string()))
        })
        .collect();
    Ok(Value::List(entries))
}

// ═══ Нaryad №253: exec-гейт serve-контекста (Вариант А владельца) ═══
//
// Политика:
// - Процесс-контекст (mlog run / check / верхний уровень serve — регистрация
//   роутов): требуется `METALOGOS_ALLOW_EXEC=1` (Наряд №97, без изменений).
// - Тело роута serve (обработчик HTTP-запроса): требуется ТОЛЬКО
//   `METALOGOS_SERVE_ALLOW_EXEC=1`. Семантика — «замена», не «AND»:
//   процесс-флаг на тела роутов НЕ распространяется. Код маршрута — часто
//   чужая/сгенерированная программа, поэтому наследование флага процесса
//   (дающее каждому роуту полный `sh -c`) закрыто.
//
// Механизм: тела роутов исполняются на выделенном blocking-потоке
// (spawn_blocking, ADR-0096). `ServeRouteExecGuard` (RAII) ставится первой
// строкой внутри spawn_blocking-замыкания обоих роут-путей
// (`execute_route_body`, `execute_route_body_vm`) в src/server.rs и
// помечает поток thread-local'ом на всё время исполнения тела.

/// Контекст вызова `exec()` / `exec_argv()` (Наряд №253, Вариант А).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExecContext {
    /// mlog run / check / верхний уровень serve: гейт `METALOGOS_ALLOW_EXEC=1`.
    Process,
    /// Тело роута serve: гейт `METALOGOS_SERVE_ALLOW_EXEC=1` (замена, не AND).
    ServeRoute,
}

thread_local! {
    static SERVE_ROUTE_CONTEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TOPLEVEL_REGISTRATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The serve process mode (Наряд №457): what context does an UNMARKED
/// thread get?
///
/// - [`ProcessMode::Process`] — the pre-№457 posture: unmarked threads are
///   `ExecContext::Process` (the permissive top-level context; the №253/№259
///   gates apply only where an explicit guard marks the thread).
/// - [`ProcessMode::Serve`] — the strict-by-default serve posture: every
///   unmarked thread is `ExecContext::ServeRoute`, EXCEPT threads
///   explicitly marked as top-level registration
///   ([`TopLevelRegistrationGuard`]). A forgotten mark now costs a
///   spurious DENIAL (loud, fails fast), not silent process rights —
///   the №457 inversion of the failure mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcessMode {
    Process,
    Serve,
}

static PROCESS_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Set the process-wide serve mode (Наряд №457). Called once in `cmd_serve`
/// before the routes are built; test surfaces that emulate the serve boot
/// call it explicitly. Process-global by design: the mode is a property of
/// the whole server process, not of a thread.
pub fn set_process_mode(mode: ProcessMode) {
    PROCESS_MODE.store(
        match mode {
            ProcessMode::Process => 0,
            ProcessMode::Serve => 1,
        },
        std::sync::atomic::Ordering::SeqCst,
    );
}

fn process_mode() -> ProcessMode {
    match PROCESS_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        1 => ProcessMode::Serve,
        _ => ProcessMode::Process,
    }
}

/// RAII-сторож serve-роут-контекста (Наряд №253).
///
/// Пока жив — текущий поток считается serve-роут-контекстом
/// (`current_exec_context() == ExecContext::ServeRoute`). Ставится внутри
/// spawn_blocking-замыкания роут-хендлеров; Drop снимает метку при выходе
/// из замыкания (включая ранние `?`-возвраты и паники раскруткой).
pub struct ServeRouteExecGuard;

impl ServeRouteExecGuard {
    pub fn new() -> Self {
        SERVE_ROUTE_CONTEXT.with(|c| c.set(true));
        ServeRouteExecGuard
    }
}

impl Default for ServeRouteExecGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ServeRouteExecGuard {
    fn drop(&mut self) {
        SERVE_ROUTE_CONTEXT.with(|c| c.set(false));
    }
}

/// RAII-сторож top-level регистрации (Наряд №457).
///
/// Пока жив — текущий поток считается top-level регистрацией: в serve-режиме
/// ([`set_process_mode(ProcessMode::Serve)`]) контекст остаётся
/// `ExecContext::Process`, как и до инверсии. Ставится на фазу регистрации
/// деклараций при старте serve (`run_server`): инициализаторы сущностей и
/// прочий верхнеуровневый код программы легитимно живут в процесс-контексте.
/// Drop снимает метку при выходе из фазы.
pub struct TopLevelRegistrationGuard;

impl TopLevelRegistrationGuard {
    pub fn new() -> Self {
        TOPLEVEL_REGISTRATION.with(|c| c.set(true));
        TopLevelRegistrationGuard
    }
}

impl Default for TopLevelRegistrationGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TopLevelRegistrationGuard {
    fn drop(&mut self) {
        TOPLEVEL_REGISTRATION.with(|c| c.set(false));
    }
}

/// Контекст exec текущего потока (Наряд №253; инверсия дефолта — Наряд №457).
///
/// Порядок разрешения:
/// 1. явная пометка serve-роут-контекста ([`ServeRouteExecGuard`]) → `ServeRoute`;
/// 2. serve-режим процесса ([`set_process_mode(ProcessMode::Serve)`]) и поток
///    НЕ помечен как top-level регистрация → `ServeRoute` (строгий дефолт);
/// 3. иначе → `Process`.
pub fn current_exec_context() -> ExecContext {
    if SERVE_ROUTE_CONTEXT.with(std::cell::Cell::get) {
        return ExecContext::ServeRoute;
    }
    if process_mode() == ProcessMode::Serve && !TOPLEVEL_REGISTRATION.with(std::cell::Cell::get) {
        return ExecContext::ServeRoute;
    }
    ExecContext::Process
}

/// SSOT-гейт `exec()` / `exec_argv()` (Наряд №253).
///
/// До №253 одно и то же условие дублировалось в `builtin_exec` и
/// `builtin_exec_argv` (политика №97). Теперь оба вызывают эту функцию;
/// контекст определяет, какой флаг требуется:
///
/// - [`ExecContext::Process`] → `METALOGOS_ALLOW_EXEC=1`;
/// - [`ExecContext::ServeRoute`] → `METALOGOS_SERVE_ALLOW_EXEC=1`
///   (процесс-флаг игнорируется — «замена», Вариант А).
///
/// Ошибки несут стабильный диагностический код `EXEC_NOT_PERMITTED`
/// (конвенция ADR-0131: UPPER_SNAKE_CASE, код — контракт, текст может
/// меняться) и называют точный флаг текущего контекста.
pub fn exec_gate(context: ExecContext) -> Result<(), String> {
    match context {
        ExecContext::ServeRoute => {
            if std::env::var("METALOGOS_SERVE_ALLOW_EXEC").unwrap_or_default() == "1" {
                Ok(())
            } else {
                Err(
                    "[EXEC_NOT_PERMITTED] exec() is denied in serve route handlers and MCP tool methods. \
                     In route bodies and tool methods set METALOGOS_SERVE_ALLOW_EXEC=1 to allow exec; \
                     the process-level METALOGOS_ALLOW_EXEC flag does NOT apply to \
                     route bodies (Naryad #253, Variant A)."
                        .to_string(),
                )
            }
        }
        ExecContext::Process => {
            if std::env::var("METALOGOS_ALLOW_EXEC").unwrap_or_default() == "1" {
                Ok(())
            } else {
                Err("[EXEC_NOT_PERMITTED] exec() is disabled by default. Set \
                     METALOGOS_ALLOW_EXEC=1 to enable — this applies to mlog run, \
                     check, and serve top-level alike. For serve route bodies set \
                     METALOGOS_SERVE_ALLOW_EXEC=1 instead (Naryad #253)."
                    .to_string())
            }
        }
    }
}

// ═══ Наряд №259: env-гейт serve-контекста ══════════════════════════════
//
// Политика:
// - Процесс-контекст (mlog run / check / repl / верхний уровень serve):
//   БЕЗ гейта — локальный скрипт читает своё окружение, это контракт
//   (№259: поведение вне serve не меняется).
// - Тело роута serve: по умолчанию ЗАПРЕЩЕНО (громко, ENV_NOT_PERMITTED).
//   Эскейп-хэтчи с ЗАМЕНАЮЩЕЙ семантикой (не AND, как в №253-А) —
//   альтернативы, любое из условий открывает чтение:
//     * `METALOGOS_SERVE_ALLOW_ENV=1` — разрешить ЛЮБОЕ чтение env в serve;
//     * `METALOGOS_ENV_ALLOWLIST="NAME1,NAME2"` — перечисленные имена
//       читаются без гейта (пустой/не задан = deny всех).
//
// Механизм: переиспользован SSOT контекста из №253-А — тот же thread-local
// (`SERVE_ROUTE_CONTEXT`) и тот же `ServeRouteExecGuard`, ставящийся первой
// строкой spawn_blocking-замыкания обоих роут-путей (TW и VM) в
// src/server.rs. Второй флаг-хак / отдельный guard НЕ вводятся (запрет
// наряда №259: «не плодить второй флаг-хак»).

/// SSOT-гейт `env()` (Наряд №259).
///
/// Контекст определяет политику:
/// - [`ExecContext::Process`] → без гейта (контракт: локальный скрипт
///   читает своё окружение; allowlist/флаги вне serve не требуются);
/// - [`ExecContext::ServeRoute`] → отказ с `ENV_NOT_PERMITTED`, если не
///   задан `METALOGOS_SERVE_ALLOW_ENV=1` (разрешить всё) ИЛИ имя не
///   входит в `METALOGOS_ENV_ALLOWLIST="NAME1,NAME2"` (точечное
///   разрешение; пустой/не заданный список = deny всех).
///
/// Ошибки несут стабильный диагностический код `ENV_NOT_PERMITTED`
/// (конвенция ADR-0131: UPPER_SNAKE_CASE, код — контракт, текст может
/// меняться) и называют точные имена переменных-флагов.
pub fn env_gate(context: ExecContext, key: &str) -> Result<(), String> {
    match context {
        // №259: вне serve поведение не меняется — гейта нет.
        ExecContext::Process => Ok(()),
        ExecContext::ServeRoute => {
            // Эскейп-хэтч 1: разрешить всё в serve.
            if std::env::var("METALOGOS_SERVE_ALLOW_ENV").unwrap_or_default() == "1" {
                return Ok(());
            }
            // Эскейп-хэтч 2: точечный allowlist имён.
            if env_allowlist_contains(key) {
                return Ok(());
            }
            Err(format!(
                "[ENV_NOT_PERMITTED] env(\"{}\") is denied in serve route handlers and MCP tool methods. \
                 In route bodies and tool methods set METALOGOS_SERVE_ALLOW_ENV=1 to allow all env \
                 reads, or add the variable name to \
                 METALOGOS_ENV_ALLOWLIST=\"NAME1,NAME2\" to allow specific \
                 variables (Naryad #259).",
                key
            ))
        }
    }
}

/// Точный поиск имени в `METALOGOS_ENV_ALLOWLIST` (Наряд №259).
///
/// Формат: имена через запятую; пробелы по краям элемента срезаются
/// (`"A, B"` = `["A", "B"]`); пустые элементы игнорируются (`"A,,B"`,
/// `""`, пробел). Переменная не задана или список пуст → deny (`false`).
/// Сравнение точное (case-sensitive) — имена переменных процесса
/// регистрозависимы на целевых платформах.
fn env_allowlist_contains(key: &str) -> bool {
    let raw = match std::env::var("METALOGOS_ENV_ALLOWLIST") {
        Ok(v) => v,
        Err(_) => return false, // не задан = deny всех
    };
    raw.split(',')
        .map(str::trim)
        .any(|name| !name.is_empty() && name == key)
}

/// `exec(cmd)` — execute a shell command and return stdout.
///
/// **Signature unchanged** (Наряд №88 Блок 1: hardened, not re-contracted).
///
/// Enhancements over pre-Н88:
/// - **Timeout** (default 30s, max 300s, configurable via
///   `METALOGOS_EXEC_TIMEOUT_SECS` env var). Process killed on timeout.
/// - **File audit log** — every invocation logged via `append_subprocess_audit`.
///   Path via `METALOGOS_AUDIT_LOG_PATH`, defaults to
///   `metalogos_subprocess_audit.log`.
///
/// The existing `sh -c` invocation is preserved for backward compatibility
/// with all .mlog code that uses `exec()`. New internal callers
/// (html_render, future builtins) use `exec_restricted` instead.
pub(crate) fn builtin_exec(args: &[Value]) -> Result<Value, String> {
    // Security (Наряд №97 → №253): unconditional deny by default.
    // №97: the previous in_server heuristic (METALOGOS_PORT / METALOGOS_DB)
    // was structurally broken — replaced by the process-flag gate.
    // №253 (Вариант А): гейт вынесен в SSOT `exec_gate(context)`; в
    // serve-роут-контексте требуется отдельный METALOGOS_SERVE_ALLOW_EXEC=1
    // (процесс-флаг на тела роутов не распространяется).
    exec_gate(current_exec_context())?;

    let cmd = expect_string_arg("exec", args, 0)?;

    // ── Timeout (Наряд №88 Блок 1.1) ──
    // Pattern: same as http_post — configurable, clamped, default with ceiling.
    let timeout_secs: u64 = match std::env::var("METALOGOS_EXEC_TIMEOUT_SECS") {
        Ok(s) => {
            let parsed = s.parse::<u64>().unwrap_or(EXEC_DEFAULT_TIMEOUT_SECS);
            let clamped = parsed.clamp(1, EXEC_MAX_TIMEOUT_SECS);
            if parsed > EXEC_MAX_TIMEOUT_SECS {
                eprintln!(
                    "[exec] timeout clamped from {} to {}s",
                    parsed, EXEC_MAX_TIMEOUT_SECS
                );
            }
            clamped
        }
        Err(_) => EXEC_DEFAULT_TIMEOUT_SECS,
    };
    let timeout = Duration::from_secs(timeout_secs);

    // Spawn with timeout
    let mut child = std::process::Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("exec(): failed to run command: {}", e))?;

    // Poll-based timeout (same pattern as exec_restricted)
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => {
                // Process exited — collect output
                let output = child
                    .wait_with_output()
                    .map_err(|e| format!("exec(): failed to read output: {}", e))?;

                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let exit_status_str = format!("{}", output.status);

                // Audit log (Блок 1.2 / Блок 3)
                append_subprocess_audit("exec", &cmd, &exit_status_str);

                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                    return Err(format!(
                        "exec() command exited with {}: {}",
                        output.status,
                        stderr.trim()
                    ));
                }
                return Ok(Value::String(stdout));
            }
            Ok(None) => {
                // Still running — check deadline
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait(); // reap

                    // Audit: timeout event
                    append_subprocess_audit(
                        "exec",
                        &cmd,
                        &format!("TIMEOUT after {}s", timeout_secs),
                    );

                    return Err(format!(
                        "exec(): timeout after {}s for command: {}",
                        timeout_secs,
                        if cmd.len() > 200 {
                            format!("{}...", crate::util::safe_byte_truncate(&cmd, 200))
                        } else {
                            cmd.clone()
                        }
                    ));
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(format!("exec(): failed to wait on child: {}", e));
            }
        }
    }
}

/// `exec_argv(binary: String, args: List<String>) -> String`
///
/// Execute a command with explicit argument list — NO shell interpretation.
/// Unlike `exec()`, this function does NOT pass arguments through `sh -c`,
/// so shell metacharacters (`;`, `&&`, `|`, `$()`) are treated as literal
/// argument content, not as shell operators.
///
/// This is the RECOMMENDED way to call external commands when any argument
/// may come from user input. Use `exec()` only for fully literal command
/// strings where no injection is possible.
///
/// Requires `exec_gate` (Наряд №253): `METALOGOS_ALLOW_EXEC=1` в
/// процесс-контексте, `METALOGOS_SERVE_ALLOW_EXEC=1` в телах роутов.
///
/// **Наряд №97 Блок 2 (P1):** added alongside `exec()` (Путь А — not replacing).
pub(crate) fn builtin_exec_argv(args: &[Value]) -> Result<Value, String> {
    // Security (№97 → №253): same gate as exec() — SSOT exec_gate(context),
    // serve-роут-контекст требует METALOGOS_SERVE_ALLOW_EXEC=1 (Вариант А).
    exec_gate(current_exec_context())?;

    if args.is_empty() {
        return Err("exec_argv() requires at least 1 argument (binary path)".to_string());
    }

    let binary = match &args[0] {
        Value::String(s) => s.clone(),
        _ => return Err("exec_argv(): first argument must be a string (binary path)".to_string()),
    };

    let argv: Vec<String> = match args.get(1) {
        Some(Value::List(items)) => items
            .iter()
            .map(|v| match v {
                Value::String(s) => Ok(s.clone()),
                _ => Err("exec_argv(): all args must be strings".to_string()),
            })
            .collect::<Result<_, _>>()?,
        Some(_) => return Err("exec_argv(): second argument must be a list of strings".to_string()),
        None => vec![],
    };

    let argv_refs: Vec<&str> = argv.iter().map(|s| s.as_str()).collect();

    // Use the same timeout configuration as exec()
    let timeout_secs: u64 = match std::env::var("METALOGOS_EXEC_TIMEOUT_SECS") {
        Ok(s) => {
            let parsed = s.parse::<u64>().unwrap_or(EXEC_DEFAULT_TIMEOUT_SECS);
            parsed.clamp(1, EXEC_MAX_TIMEOUT_SECS)
        }
        Err(_) => EXEC_DEFAULT_TIMEOUT_SECS,
    };
    let timeout = Duration::from_secs(timeout_secs);

    let result = exec_restricted(&binary, &argv_refs, timeout);

    // Audit log
    let detail = format!("{} {:?}", binary, argv_refs);
    match result {
        Ok(output) => {
            let exit_status_str = format!("{}", output.status);
            append_subprocess_audit("exec_argv", &detail, &exit_status_str);

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                return Err(format!(
                    "exec_argv() command exited with {}: {}",
                    output.status,
                    stderr.trim()
                ));
            }
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            Ok(Value::String(stdout))
        }
        Err(e) => {
            append_subprocess_audit("exec_argv", &detail, &format!("ERROR: {}", e));
            Err(format!("exec_argv({}): {}", binary, e))
        }
    }
}

/// `git_push(message?) -> String` — git add/commit/push via subprocess.
/// Uses GITHUB_TOKEN and GITHUB_REPO env vars for authentication.
/// Usage: git_push("commit message") -> "ok" | "nothing to commit" | error
pub(crate) fn builtin_git_push(args: &[Value]) -> Result<Value, String> {
    let message = match args.first() {
        Some(Value::String(s)) => s.clone(),
        _ => "Auto commit".to_string(),
    };

    let run = |cmd: &str, cmd_args: &[&str]| -> Result<String, String> {
        let output = std::process::Command::new(cmd)
            .args(cmd_args)
            .output()
            .map_err(|e| format!("git_push(): {} failed: {}", cmd, e))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(format!(
                "git_push(): {} exited with {}: {}",
                cmd,
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    };

    run("git", &["add", "."])?;

    // Check if there's anything to commit
    let status = run("git", &["status", "--porcelain"])?;
    if status.trim().is_empty() {
        return Ok(Value::String("nothing to commit".to_string()));
    }

    run("git", &["commit", "-m", &message])?;

    // Push using token from env
    let token = std::env::var("GITHUB_TOKEN").unwrap_or_default();
    let repo = std::env::var("GITHUB_REPO").unwrap_or_default();
    if token.is_empty() || repo.is_empty() {
        return Err("git_push(): GITHUB_TOKEN or GITHUB_REPO env var not set".to_string());
    }

    let remote = format!("https://{}@github.com/{}.git", token, repo);
    run("git", &["push", &remote, "main"])?;

    Ok(Value::String("ok".to_string()))
}

// ── html_render (Наряд №88 Блок 2) ──

/// `html_render(html, width, height) -> String`
///
/// Render self-contained HTML to a PNG screenshot using a headless
/// Chromium/Chrome binary. Returns the path to the generated PNG file.
///
/// **Configuration:** `METALOGOS_BROWSER_BIN` env var must point to a
/// Chromium/Chrome binary. No default path is assumed — environments
/// differ, and guessing wrong produces confusing errors.
///
/// **Security model:**
/// - Uses `exec_restricted` — arguments passed as OS array, NO shell
///   interpretation. Shell metacharacters in HTML cannot be injected
///   into the command line.
/// - HTML is written to a temporary file before being passed to the
///   browser, avoiding argument-length limits and escaping issues.
/// - **Network isolation is NOT enforced at the OS level** (no
///   namespaces/seccomp). `html_render` is designed for
///   **self-contained HTML** — inline styles, `data:` URIs for images,
///   no external `<img src="http://...">` or `<script src="http://...">`.
///   If the HTML references external resources, the browser MAY fetch
///   them depending on its configuration and network access. This is
///   documented, not hidden: the caller is responsible for ensuring
///   self-contained input.
///
/// **Timeout:** default 30s, max 120s (more generous than exec() because
/// browser rendering of complex pages can be slow). Configurable via
/// `METALOGOS_HTML_RENDER_TIMEOUT_SECS`.
///
/// **Audit:** every invocation logged via `append_subprocess_audit`
/// (same audit trail as `exec`).
pub(crate) fn builtin_html_render(args: &[Value]) -> Result<Value, String> {
    let html = expect_string_arg("html_render", args, 0)?;
    let width = match args.get(1) {
        Some(Value::Float(f)) => *f as u32,
        other => {
            return Err(format!(
                "html_render: width (arg 1) must be a number, got {:?}",
                other
            ))
        }
    };
    let height = match args.get(2) {
        Some(Value::Float(f)) => *f as u32,
        other => {
            return Err(format!(
                "html_render: height (arg 2) must be a number, got {:?}",
                other
            ))
        }
    };

    if width == 0 || height == 0 {
        return Err("html_render: width and height must be > 0".to_string());
    }

    // ── Browser binary (Блок 2: configuration) ──
    let browser_bin = match std::env::var("METALOGOS_BROWSER_BIN") {
        Ok(path) => path,
        Err(_) => {
            return Err("html_render: METALOGOS_BROWSER_BIN not set. \
                 Point it to a Chromium/Chrome binary to enable this feature."
                .to_string());
        }
    };

    // Verify the binary exists before spawning
    if !std::path::Path::new(&browser_bin).exists() {
        return Err(format!(
            "html_render: METALOGOS_BROWSER_BIN '{}' does not exist or is not executable",
            browser_bin
        ));
    }

    // ── Write HTML to temporary file (avoids shell-escaping issues) ──
    let unique_id = uuid::Uuid::new_v4();
    let html_file = format!("_html_render_{}.html", unique_id);
    let out_file = format!("_html_render_{}.png", unique_id);

    // №475: html_render temp-file plumbing for the EXTERNAL browser
    // process (uuid-named, absolute argv contract) — host mechanics.
    #[allow(clippy::disallowed_methods)]
    std::fs::write(&html_file, html.as_bytes()).map_err(|e| {
        format!(
            "html_render: failed to write temporary HTML file '{}': {}",
            html_file, e
        )
    })?;

    // ── Build argument array (NO shell — exec_restricted) ──
    let window_size = format!("{},{}", width, height);
    let screenshot_arg = format!("--screenshot={}", out_file);

    let browser_args = &[
        "--headless",
        "--disable-gpu",
        "--no-sandbox",
        &screenshot_arg,
        &format!("--window-size={}", window_size),
        "--virtual-time-budget=2000",
        &html_file,
    ];

    // ── Timeout (Блок 2: separate from exec) ──
    let timeout_secs: u64 = match std::env::var("METALOGOS_HTML_RENDER_TIMEOUT_SECS") {
        Ok(s) => {
            let parsed = s.parse::<u64>().unwrap_or(HTML_RENDER_DEFAULT_TIMEOUT_SECS);
            let clamped = parsed.clamp(1, HTML_RENDER_MAX_TIMEOUT_SECS);
            if parsed > HTML_RENDER_MAX_TIMEOUT_SECS {
                eprintln!(
                    "[html_render] timeout clamped from {} to {}s",
                    parsed, HTML_RENDER_MAX_TIMEOUT_SECS
                );
            }
            clamped
        }
        Err(_) => HTML_RENDER_DEFAULT_TIMEOUT_SECS,
    };
    let timeout = Duration::from_secs(timeout_secs);

    // ── Execute via exec_restricted (Блок 2: no shell interpretation) ──
    let result = exec_restricted(&browser_bin, browser_args, timeout);

    // Clean up temp HTML file (best-effort)
    // №475: html_render temp cleanup (host mechanics — see above).
    #[allow(clippy::disallowed_methods)]
    let _ = std::fs::remove_file(&html_file);

    match result {
        Ok(output) => {
            let exit_status_str = format!("{}", output.status);

            // Audit log (Блок 3)
            append_subprocess_audit(
                "html_render",
                &format!("{}x{} -> {}", width, height, out_file),
                &exit_status_str,
            );

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                // Clean up output file if created despite failure
                // №475: html_render temp cleanup (host mechanics — see above).
                #[allow(clippy::disallowed_methods)]
                let _ = std::fs::remove_file(&out_file);
                return Err(format!(
                    "html_render: browser exited with {}: {}",
                    output.status,
                    stderr.trim()
                ));
            }

            // Verify the output file was created
            if !std::path::Path::new(&out_file).exists() {
                return Err(format!(
                    "html_render: browser exited successfully but output file '{}' not found",
                    out_file
                ));
            }

            Ok(Value::String(out_file))
        }
        Err(e) => {
            // Clean up output file if created despite error
            // №475: html_render temp cleanup (host mechanics — see above).
            #[allow(clippy::disallowed_methods)]
            let _ = std::fs::remove_file(&out_file);

            // Audit: error event
            append_subprocess_audit(
                "html_render",
                &format!("{}x{} -> {}", width, height, out_file),
                &format!("ERROR: {}", e),
            );

            Err(format!("html_render: {}", e))
        }
    }
}

#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use crate::interpreter::{SecretString, Value};

    #[test]
    fn print_rejects_secret() {
        let secret = Value::Secret(SecretString::new("s3cr3t".into()));
        let err = builtin_print(&[secret]).unwrap_err();
        assert!(
            err.contains("Secret") && err.contains("refused"),
            "unexpected message: {}",
            err
        );
    }

    #[test]
    fn print_allows_string() {
        let ok = builtin_print(&[Value::String("hello".into())]).unwrap();
        match ok {
            Value::String(s) => assert_eq!(s, "hello"),
            other => panic!("expected String, got {}", other.type_name()),
        }
    }
}

// ── Наряд №131: sandbox_path — канонизация против обхода через симлинки ──
#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod tests_n131 {
    use super::*;
    use serial_test::serial;
    use std::fs;
    use std::path::PathBuf;

    /// Create a temp dir, change CWD to it, run f, restore CWD, cleanup.
    pub(super) fn with_temp_sandbox(name: &str, f: impl FnOnce()) {
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("setup");
        let prev = std::env::current_dir().expect("get cwd");
        std::env::set_current_dir(&dir).expect("chdir");
        f();
        std::env::set_current_dir(&prev).expect("restore cwd");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Create a temp dir, return its path (caller manages lifetime).
    pub(super) fn make_temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("setup");
        dir
    }

    // ── C1: обычный относительный путь внутри директории ──

    #[test]
    #[serial]
    fn n131_normal_relative_read() {
        with_temp_sandbox("metalogos_n131_c1r", || {
            fs::write("existing.txt", "data").unwrap();
            assert!(sandbox_path("existing.txt").is_ok());
        });
    }

    #[test]
    #[serial]
    fn n131_normal_relative_write() {
        with_temp_sandbox("metalogos_n131_c1w", || {
            // "new.txt" does not exist — ForWrite canonicalizes parent only
            assert!(sandbox_path_ex("new.txt", SandboxMode::ForWrite).is_ok());
        });
    }

    // ── C2: симлинк на файл снаружи — отклонён ──

    #[test]
    #[serial]
    fn n131_symlink_to_outside_file_rejected() {
        let sandbox = make_temp_dir("metalogos_n131_c2a_sandbox");
        let outside = make_temp_dir("metalogos_n131_c2a_outside");

        // Secret file outside sandbox
        let secret = outside.join("secret.txt");
        fs::write(&secret, "TOP SECRET").unwrap();

        // Symlink inside sandbox → outside
        let link = sandbox.join("escape");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&secret, &link).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = sandbox_path("escape");
        std::env::set_current_dir(&prev).unwrap();

        assert!(
            result.is_err(),
            "symlink to outside must be rejected: {:?}",
            result
        );
        let err = result.unwrap_err();
        assert!(
            err.contains("escapes sandbox"),
            "expected 'escapes sandbox', got: {}",
            err
        );

        let _ = fs::remove_dir_all(&sandbox);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    #[serial]
    fn n131_symlink_via_subdir_rejected() {
        let sandbox = make_temp_dir("metalogos_n131_c2b_sandbox");
        let outside = make_temp_dir("metalogos_n131_c2b_outside");

        let secret = outside.join("data.bin");
        fs::write(&secret, "binary").unwrap();

        let sub = sandbox.join("sub");
        fs::create_dir_all(&sub).unwrap();
        let link = sub.join("link");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&secret, &link).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = sandbox_path("sub/link");
        std::env::set_current_dir(&prev).unwrap();

        assert!(
            result.is_err(),
            "symlink via subdir must be rejected: {:?}",
            result
        );

        let _ = fs::remove_dir_all(&sandbox);
        let _ = fs::remove_dir_all(&outside);
    }

    // ── C3: write на новый файл — не ломается ──

    #[test]
    #[serial]
    fn n131_write_new_file_passes() {
        with_temp_sandbox("metalogos_n131_c3a", || {
            assert!(sandbox_path_ex("brand_new.txt", SandboxMode::ForWrite).is_ok());
        });
    }

    #[test]
    #[serial]
    fn n131_write_new_in_subdir_passes() {
        with_temp_sandbox("metalogos_n131_c3b", || {
            fs::create_dir_all("sub").unwrap();
            assert!(sandbox_path_ex("sub/new.txt", SandboxMode::ForWrite).is_ok());
        });
    }

    // ── C3b: write через симлинк-директорию наружу — отклонён ──

    #[test]
    #[serial]
    fn n131_write_via_symlink_dir_rejected() {
        let sandbox = make_temp_dir("metalogos_n131_c3c_sandbox");
        let outside = make_temp_dir("metalogos_n131_c3c_outside");

        // Symlink *directory* inside sandbox → outside
        let link = sandbox.join("escape_dir");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(&outside, &link).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = sandbox_path_ex("escape_dir/evil.txt", SandboxMode::ForWrite);
        std::env::set_current_dir(&prev).unwrap();

        assert!(
            result.is_err(),
            "write via symlink dir must be rejected: {:?}",
            result
        );
        let err = result.unwrap_err();
        assert!(
            err.contains("escapes sandbox"),
            "expected 'escapes sandbox', got: {}",
            err
        );

        let _ = fs::remove_dir_all(&sandbox);
        let _ = fs::remove_dir_all(&outside);
    }

    // ── C4: существующие текстовые проверки не сломаны ──

    #[test]
    fn n131_absolute_path_rejected() {
        let result = sandbox_path("/etc/passwd");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("absolute paths not allowed"));
    }

    #[test]
    fn n131_dotdot_rejected() {
        let result = sandbox_path("../../etc/passwd");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("path traversal"));
    }

    // ── Additional: broken symlink ──

    #[test]
    #[serial]
    fn n131_broken_symlink_rejected() {
        let sandbox = make_temp_dir("metalogos_n131_broken");

        let link = sandbox.join("dangling");
        #[cfg(unix)]
        std::os::unix::fs::symlink("/nonexistent/target", &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file("/nonexistent/target", &link).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = sandbox_path("dangling");
        std::env::set_current_dir(&prev).unwrap();

        // Broken symlink: canonicalize fails → rejected
        assert!(
            result.is_err(),
            "broken symlink must be rejected: {:?}",
            result
        );

        let _ = fs::remove_dir_all(&sandbox);
    }
}

// ── Наряд №252: write-path TOCTOU / planted final-component symlink ──
#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod tests_n252 {
    use super::tests_n131::{make_temp_dir, with_temp_sandbox};
    use super::*;
    use serial_test::serial;
    use std::fs;

    // Unix-only: planted symlinks are the repro'd attack class (№252).
    // The full write_file call chain is exercised — not just
    // sandbox_path_ex — because the bug lived between the check and
    // the use (fs::write followed the planted symlink).

    #[test]
    #[cfg(unix)]
    #[serial]
    fn n252_write_through_planted_symlink_denied() {
        let sandbox = make_temp_dir("metalogos_n252_w_link");
        let outside = make_temp_dir("metalogos_n252_w_out");
        fs::write(outside.join("secret"), "TOP SECRET").unwrap();

        // Plant: a.txt (inside sandbox) → outside secret file
        std::os::unix::fs::symlink(outside.join("secret"), sandbox.join("a.txt")).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = builtin_write_file(&[
            Value::String("a.txt".to_string()),
            Value::String("EVIL".to_string()),
        ]);
        std::env::set_current_dir(&prev).unwrap();

        // Loud error, NOT soft "" — and the outside file is untouched.
        assert!(
            result.is_err(),
            "planted-symlink write must be denied: {:?}",
            result
        );
        assert!(
            result.unwrap_err().contains("escapes sandbox"),
            "expected 'escapes sandbox'"
        );
        assert_eq!(
            fs::read_to_string(outside.join("secret")).unwrap(),
            "TOP SECRET",
            "outside file must be untouched"
        );

        let _ = fs::remove_dir_all(&sandbox);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    #[cfg(unix)]
    #[serial]
    fn n252_append_through_planted_symlink_denied() {
        let sandbox = make_temp_dir("metalogos_n252_a_link");
        let outside = make_temp_dir("metalogos_n252_a_out");
        fs::write(outside.join("secret"), "TOP SECRET").unwrap();

        std::os::unix::fs::symlink(outside.join("secret"), sandbox.join("log.txt")).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = builtin_append_file(&[
            Value::String("log.txt".to_string()),
            Value::String("EVIL".to_string()),
        ]);
        std::env::set_current_dir(&prev).unwrap();

        assert!(
            result.is_err(),
            "planted-symlink append must be denied: {:?}",
            result
        );
        assert_eq!(
            fs::read_to_string(outside.join("secret")).unwrap(),
            "TOP SECRET",
            "outside file must be untouched"
        );

        let _ = fs::remove_dir_all(&sandbox);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    #[cfg(unix)]
    #[serial]
    fn n252_write_broken_symlink_loud() {
        let sandbox = make_temp_dir("metalogos_n252_dangling");
        std::os::unix::fs::symlink("/nonexistent/n252_target", sandbox.join("dangling.txt"))
            .unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = builtin_write_file(&[
            Value::String("dangling.txt".to_string()),
            Value::String("x".to_string()),
        ]);
        std::env::set_current_dir(&prev).unwrap();

        assert!(
            result.is_err(),
            "broken symlink write must be loud: {:?}",
            result
        );
        assert!(
            result.unwrap_err().contains("cannot resolve"),
            "expected 'cannot resolve'"
        );

        let _ = fs::remove_dir_all(&sandbox);
    }

    #[test]
    #[cfg(unix)]
    #[serial]
    fn n252_write_dir_instead_of_file_loud() {
        with_temp_sandbox("metalogos_n252_dir", || {
            fs::create_dir("adir").unwrap();
            let result = builtin_write_file(&[
                Value::String("adir".to_string()),
                Value::String("x".to_string()),
            ]);
            assert!(
                result.is_err(),
                "directory write must be loud: {:?}",
                result
            );
        });
    }

    #[test]
    #[cfg(unix)]
    #[serial]
    fn n252_read_via_in_sandbox_symlink_ok() {
        with_temp_sandbox("metalogos_n252_r_link", || {
            fs::write("real.txt", "inner").unwrap();
            std::os::unix::fs::symlink("real.txt", "alias.txt").unwrap();
            // In-sandbox symlink: reads still resolve (canonical return,
            // prefix holds) — the sandbox is not a symlink ban.
            match builtin_read_file(&[Value::String("alias.txt".to_string())]) {
                Ok(Value::String(s)) => assert_eq!(s, "inner"),
                other => panic!("expected inner content, got {:?}", other),
            }
        });
    }

    #[test]
    #[serial]
    fn n252_write_new_and_overwrite_regular_file_ok() {
        with_temp_sandbox("metalogos_n252_plain", || {
            // New file: create_new path
            match builtin_write_file(&[
                Value::String("new.txt".to_string()),
                Value::String("one".to_string()),
            ]) {
                Ok(Value::String(s)) => assert_eq!(s, "ok"),
                other => panic!("new-file write failed: {:?}", other),
            }
            // Existing regular file: AlreadyExists → canonical + O_NOFOLLOW path
            match builtin_write_file(&[
                Value::String("new.txt".to_string()),
                Value::String("two".to_string()),
            ]) {
                Ok(Value::String(s)) => assert_eq!(s, "ok"),
                other => panic!("overwrite write failed: {:?}", other),
            }
            assert_eq!(fs::read_to_string("new.txt").unwrap(), "two");
            // Append into the same contract
            match builtin_append_file(&[
                Value::String("new.txt".to_string()),
                Value::String("+".to_string()),
            ]) {
                Ok(Value::String(s)) => assert_eq!(s, "ok"),
                other => panic!("append failed: {:?}", other),
            }
            assert_eq!(fs::read_to_string("new.txt").unwrap(), "two+");
        });
    }

    #[test]
    #[serial]
    fn n252_forwrite_returns_canonical_parent_join_name() {
        with_temp_sandbox("metalogos_n252_canon", || {
            let got = sandbox_path_ex("new.txt", SandboxMode::ForWrite).unwrap();
            let base = std::env::current_dir().unwrap().canonicalize().unwrap();
            assert_eq!(got, base.join("new.txt"), "must be canonical parent + name");
        });
    }
}

#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod tests_n254 {
    use super::*;
    use serial_test::serial;
    use std::fs;

    /// Хелпер: Value::String -> String (Value не реализует PartialEq).
    fn s(v: Value) -> String {
        match v {
            Value::String(sv) => sv,
            other => panic!(
                "expected Value::String, got different variant ({:?})",
                std::mem::discriminant(&other)
            ),
        }
    }

    // ── Наряд №254: read_file/delete_file разделяют «нет файла» (soft)
    //    и «нарушение песочницы» (loud [SANDBOX_VIOLATION]); write_file/
    //    append_file несут код на громких отказах (громкость — с №252). ──

    #[test]
    #[serial]
    fn n254_read_missing_file_refuses_loudly_since_v0280() {
        super::tests_n131::with_temp_sandbox("metalogos_n254_soft", || {
            // №563: the №531 transition ended with v0.28.0 — the loud flip
            // this pin promised; the soft surface is read_file_or only.
            let err =
                builtin_read_file(&[Value::String("нет_такого.txt".to_string())]).unwrap_err();
            assert!(
                err.contains("[IO_ERROR]"),
                "нет файла = громкий отказ с кодом (№563), got: {}",
                err
            );
        });
    }

    #[test]
    #[serial]
    fn n254_read_traversal_is_loud() {
        super::tests_n131::with_temp_sandbox("metalogos_n254_trav", || {
            let err = builtin_read_file(&[Value::String("../x".to_string())]).unwrap_err();
            assert!(
                err.contains("[SANDBOX_VIOLATION]"),
                "код обязателен, got: {}",
                err
            );
            assert!(err.contains("path traversal"), "got: {}", err);
        });
    }

    #[test]
    #[serial]
    fn n254_read_absolute_is_loud() {
        super::tests_n131::with_temp_sandbox("metalogos_n254_abs", || {
            let err = builtin_read_file(&[Value::String("/etc/passwd".to_string())]).unwrap_err();
            assert!(err.contains("[SANDBOX_VIOLATION]"), "got: {}", err);
            assert!(err.contains("absolute paths not allowed"), "got: {}", err);
        });
    }

    #[test]
    #[serial]
    fn n254_read_symlink_escape_is_loud() {
        let sandbox = super::tests_n131::make_temp_dir("metalogos_n254_esc_sandbox");
        let outside = super::tests_n131::make_temp_dir("metalogos_n254_esc_outside");
        let secret = outside.join("secret.txt");
        fs::write(&secret, "TOP SECRET").unwrap();
        let link = sandbox.join("escape");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(&secret, &link).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = builtin_read_file(&[Value::String("escape".to_string())]);
        std::env::set_current_dir(&prev).unwrap();

        let err = result.unwrap_err();
        assert!(
            err.contains("[SANDBOX_VIOLATION]") && err.contains("escapes sandbox"),
            "got: {}",
            err
        );
        let _ = fs::remove_dir_all(&sandbox);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    #[serial]
    fn n254_read_dangling_symlink_is_loud() {
        // Битый symlink: звено существует (symlink_metadata Ok), canonicalize
        // падает → нарушение №131 теперь ГРОМКОЕ, не молчалка.
        let sandbox = super::tests_n131::make_temp_dir("metalogos_n254_dangling");
        let link = sandbox.join("dangling");
        #[cfg(unix)]
        std::os::unix::fs::symlink(sandbox.join("nowhere.txt"), &link).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(sandbox.join("nowhere.txt"), &link).unwrap();

        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&sandbox).unwrap();
        let result = builtin_read_file(&[Value::String("dangling".to_string())]);
        std::env::set_current_dir(&prev).unwrap();

        let err = result.unwrap_err();
        assert!(err.contains("[SANDBOX_VIOLATION]"), "got: {}", err);
        let _ = fs::remove_dir_all(&sandbox);
    }

    #[test]
    #[serial]
    fn n254_delete_missing_soft_traversal_loud() {
        super::tests_n131::with_temp_sandbox("metalogos_n254_del", || {
            let out = builtin_delete_file(&[Value::String("нет_такого.txt".to_string())]).unwrap();
            assert_eq!(s(out), "", "нет файла = мягко");
            let err = builtin_delete_file(&[Value::String("../x".to_string())]).unwrap_err();
            assert!(err.contains("[SANDBOX_VIOLATION]"), "got: {}", err);
        });
    }

    #[test]
    #[serial]
    fn n254_write_append_traversal_loud() {
        super::tests_n131::with_temp_sandbox("metalogos_n254_wr", || {
            let err = builtin_write_file(&[
                Value::String("../x".to_string()),
                Value::String("v".to_string()),
            ])
            .unwrap_err();
            assert!(err.contains("[SANDBOX_VIOLATION]"), "got: {}", err);
            let err = builtin_append_file(&[
                Value::String("../x".to_string()),
                Value::String("v".to_string()),
            ])
            .unwrap_err();
            assert!(err.contains("[SANDBOX_VIOLATION]"), "got: {}", err);
        });
    }

    #[test]
    #[serial]
    fn n254_positive_path_unbroken() {
        super::tests_n131::with_temp_sandbox("metalogos_n254_ok", || {
            let out = builtin_write_file(&[
                Value::String("f.txt".to_string()),
                Value::String("hi".to_string()),
            ])
            .unwrap();
            assert_eq!(s(out), "ok");
            let out = builtin_read_file(&[Value::String("f.txt".to_string())]).unwrap();
            assert_eq!(s(out), "hi");
            let out = builtin_append_file(&[
                Value::String("f.txt".to_string()),
                Value::String("!".to_string()),
            ])
            .unwrap();
            assert_eq!(s(out), "ok");
            let out = builtin_read_file(&[Value::String("f.txt".to_string())]).unwrap();
            assert_eq!(s(out), "hi!");
            let out = builtin_delete_file(&[Value::String("f.txt".to_string())]).unwrap();
            assert_eq!(s(out), "ok");
            // №563: the read after the delete is the LOUD refusal (the
            // soft empty-string contract ended with v0.28.0).
            let err = builtin_read_file(&[Value::String("f.txt".to_string())]).unwrap_err();
            assert!(
                err.contains("[IO_ERROR]"),
                "после удаления — громкий отказ (№563), got: {}",
                err
            );
        });
    }
}

// ── Н455: unit tests for the sensitive-path matcher (pure, no IO) ──────

#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod n455_matcher_tests {
    use super::{sensitive_allowlisted, sensitive_path_match};

    #[test]
    fn n455_deny_list_matches_the_audit_vocabulary() {
        // .env* — the audit's exact exploit
        assert!(sensitive_path_match(".env"));
        assert!(sensitive_path_match(".env.local"));
        assert!(sensitive_path_match("conf/.env.production"));
        // databases
        assert!(sensitive_path_match("data.db"));
        assert!(sensitive_path_match("store.sqlite"));
        assert!(sensitive_path_match("store.sqlite-wal"));
        assert!(sensitive_path_match("db/app.db"));
        // №475 (task 4): the SQLite sidecars of a bare .db name — the
        // `ends_with(".db")` gap the audit named
        assert!(sensitive_path_match("app.db-wal"));
        assert!(sensitive_path_match("app.db-journal"));
        assert!(sensitive_path_match("app.db-shm"));
        // №475 (task 4): the credential-name classes
        assert!(sensitive_path_match("certs/server.pem"));
        assert!(sensitive_path_match("host.key"));
        assert!(sensitive_path_match(".ssh/id_rsa"));
        assert!(sensitive_path_match("keys/id_ed25519"));
        assert!(sensitive_path_match(".netrc"));
        assert!(sensitive_path_match(".npmrc"));
        assert!(sensitive_path_match("credentials.json"));
        // git metadata and the .mlog data zone
        assert!(sensitive_path_match(".git/config"));
        assert!(sensitive_path_match(".git/objects/ab/cd"));
        assert!(sensitive_path_match(".mlog/secrets"));
        // the grammar and the project manifest
        assert!(sensitive_path_match("metalogos.toml"));
        assert!(sensitive_path_match("prog.mlog"));
        assert!(sensitive_path_match("examples/p102_secret_patterns.mlog"));
        // innocent names pass
        assert!(!sensitive_path_match("notes.txt"));
        assert!(!sensitive_path_match("data/users.csv"));
        assert!(!sensitive_path_match("report.md"));
        assert!(!sensitive_path_match("environment.txt"));
        // a literal `.env` COMPONENT below the top still matches (any depth)
        assert!(sensitive_path_match("backups/old/.env"));
    }

    #[test]
    #[serial_test::serial]
    fn n455_allowlist_matches_raw_path_or_file_name() {
        // SAFETY: single-threaded per test binary is NOT enough for env —
        // serial_test is a dev-dependency of tests/, here we only read the
        // variable; the value is set and removed inside the lock below.
        std::env::set_var("METALOGOS_SENSITIVE_PATH_ALLOWLIST", ".env, keys/prod.pem");
        assert!(sensitive_allowlisted(".env"));
        assert!(sensitive_allowlisted("conf/.env")); // by file name
        assert!(sensitive_allowlisted("keys/prod.pem"));
        assert!(!sensitive_allowlisted("data.db"));
        assert!(!sensitive_allowlisted(".env.local")); // exact names only
        std::env::remove_var("METALOGOS_SENSITIVE_PATH_ALLOWLIST");
        assert!(!sensitive_allowlisted(".env")); // unset = deny
    }
}
