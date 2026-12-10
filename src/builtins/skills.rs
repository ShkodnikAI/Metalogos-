// ── Naryad №1067 (MX-006, P1, issue #2220): the approved-only skill
// reader ──
//
// `skill_read(name)` is the ONLY in-language door to an installed
// skill's SKILL.md. The generic file surfaces can never reach the pack:
// the store lives under `.metalogos/**`, which is on the №455
// sensitive-path deny vocabulary (src/builtins/io.rs) — a program
// cannot read a pending skill through `read_file`/`read_file_tokens`
// even by spelling the path. Every content injection therefore passes
// this gate, and the gate refuses (fail-closed, the named-code form):
// an unknown name, a pending pack, and a pack whose bytes diverge from
// the sha256 recorded at install (the tamper case — the divergence also
// lands a `tamper` event in the registry journal). The content enters
// the program `untrusted` (the read_file family ground): a skill file
// is instructions composed by someone else — exactly the payload the
// issue's prompt-injection posture treats as hostile until approved.

use super::core::expect_string_arg;
use crate::interpreter::Value;

/// `skill_read(name)` — the approved pack's SKILL.md as
/// `Struct<SkillDoc>{name, content, chars, tokens}`. The token estimate
/// rides the same `chars/4` heuristic as `read_file_tokens`/
/// `estimate_tokens` (one accounting rule across the readers).
pub fn builtin_skill_read(args: &[Value]) -> Result<Value, String> {
    let name = expect_string_arg("skill_read", args, 0)?;
    let doc = crate::skills::skill_read(&name).map_err(|e| format!("skill_read(): {e}"))?;
    Ok(Value::Struct {
        type_name: "SkillDoc".to_string(),
        fields: [
            ("name".to_string(), Value::String(doc.name)),
            ("content".to_string(), Value::String(doc.content)),
            ("chars".to_string(), Value::Float(doc.chars)),
            ("tokens".to_string(), Value::Float(doc.tokens)),
        ]
        .into_iter()
        .collect(),
    })
}
