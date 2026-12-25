# Syntax Reference

Complete reference for METALOGOS surface syntax as implemented in v0.8.0.

## Comments

```mlog
// single-line comment
```

## Declarations

Every `.mlog` file is a sequence of top-level declarations (24 types).

### Entity (simple)

```mlog
// doc-test: skip
entity name: Type = value
```

Declares a named value of a given type.

```mlog
entity greeting: String = "Hello"
entity score: Float = 42.5
entity api_key: Secret = env_or("API_KEY", "not-configured")
```

### Entity Type

```mlog
entity TypeName { field: Type, field: Type = default }
```

Defines a structured type schema with named fields.

```mlog
// doc-test: skip
entity Message {
  text: String,
  urgency: Float
}
```

### Entity Record

```mlog
// doc-test: skip
entity name: TypeName = { field: value, ... }
```

Creates an instance of an entity type.

```mlog
// doc-test: skip
entity msg: Message = { text: "Help!", urgency: 0.9 }
```

### Pattern

```mlog
// doc-test: skip
pattern Name(param: Type, ...) -> ReturnType {
  // body with statements
  return expr
}
```

A pure function. Parameters are positional and typed.

```mlog
pattern Shout(s: String) -> String { return upper(s) + "!" }
pattern Add(a: Float, b: Float) -> Float { return a + b }
```

### Learnable Pattern

```mlog
// doc-test: skip
learnable pattern Name(param: Type, ...) -> ReturnType {
  prompt: "instruction for LLM"
}
```

A pattern backed by a language model. The body fields (`prompt`,
`context`, `context_strategy`, `conversation`, `model`, `max_tokens`,
`cache`, `cache_ttl`, `cache_semantic`, `cache_threshold`,
`max_context_tokens`, `distill_to`, `distill_after`, `fallback_if`,
`distill_min_accuracy`, `distill_margin`) may appear in ANY order
(Naryad #490); each may appear at most once — a duplicate is a loud
parse error naming the field and its position.

```mlog
learnable pattern Classify(text: String) -> String {
  prompt: "Classify: question | complaint | greeting"
}
```

### Flow

```mlog
// doc-test: skip
flow Name { input: Type = source -> step1 -> step2 -> output }
```

A data pipeline. Data flows left-to-right through pattern invocations.

```mlog
// doc-test: skip
flow Main { input: String = greeting -> Shout -> output }
```

### Flow with Branching

```mlog
// doc-test: skip
flow Name {
  input: Type = source -> Triage -> output
  Triage {
    label1 (condition) -> TargetPattern
    label2 (condition) -> TargetPattern
  }
}
```

### Fluid

```mlog
// doc-test: skip
fluid name = Type1[value1][confidence1] or Type2[value2][confidence2]
```

A superposition of typed variants with confidence scores. Note: confidence does not propagate through pattern calls — it collapses at the point of use (see ADR-0089).

```mlog
// doc-test: skip
fluid x = Float[42.0][0.9] or String["answer"][0.1]
```

### Rule

```mlog
// doc-test: skip
rule If(target.field op value) then target.field = new_value
rule If(condition) then target.field = value with priority=N
```

The comparison operators are `>`, `<`, `>=`, `<=`, `==`, `!=` (№510:
the comparison path is grammar-reachable and compiles honestly on both
backends — previously every comparison operator, not just `!=`, failed
to parse in rule conditions, and only `contains` worked). Conditions
may also use `contains` for substring checks on strings.

### Memory

```mlog
// doc-test: skip
memorize "fact" with priority=0.9
forget "query" after N.days
```

The `memory { ... }` declaration's body fields (`kv`, `persist`) may
appear in ANY order (Naryad #508); each may appear at most once — a
duplicate is a loud parse error naming the field and its position.

### Adaptation

```mlog
// doc-test: skip
adapt PatternName add_example("input", "output")
```

### Mutation

```mlog
// doc-test: skip
mutate PatternName {
  add_example("input", "output")
  rollback_if: accuracy op threshold
}
```

### Sandbox

```mlog
// doc-test: skip
sandbox name {
  allowed: [capability, ...],
  forbidden: [capability, ...],
  timeout: N
}
```

The body fields (`allowed`, `forbidden`, `timeout`) may appear in ANY
order (Naryad #508); each may appear at most once — a duplicate is a
loud parse error naming the field and its position.

### Import

```mlog
// doc-test: skip
import std/module
import std/string as str
```

### Relate

```mlog
relate "from" to "to" as "relation"
```

### Server (HTTP)

The body fields (`port`, `host`, `middleware`, `rate_limit`,
`redact_mode`) and `route` blocks may appear in ANY order (Naryad
#490); each scalar field may appear at most once — a duplicate is a
loud parse error naming the field and its position.

```mlog
// doc-test: skip
server {
  port: 8080
  route "/api/items" method=GET { ... }
  route "/api/items" method=POST requires=[admin] { ... }
}
```

### Template

```mlog
// doc-test: skip
template Page(title: String) -> Html {
  <h1>{{ title }}</h1>
}
```

Placeholders auto-escape (the XSS-safe default). The pipe grammar has
ONE stage — the safe stage `{{ param | safe }}` (№695, ADR-0188
phase 2): the value rides RAW, and the raw landing is honest by
construction — the parameter must be declared `Html`
(`SAFE_PIPE_NOT_HTML` refuses at check time on both backends) and the
value must come from an explicit Html producer (the runtime backstop
refuses a plain String). Every unrecognized pipe form refuses loudly.

```mlog
// doc-test: skip
template Layout(title: String, content: Html) -> Html {
  <html><head><title>{{ title }}</title></head>
  <body>{{ content | safe }}</body></html>
}
```

### Tool

```mlog
// doc-test: skip
tool telegram {
  send(chat_id: String, text: String) -> String { ... }
}
```

### Hook

```mlog
// doc-test: skip
hook before_pattern { print("calling: " + pattern_name) }
hook after_pattern { print("result: " + to_string(result)) }
```

### Eval

```mlog
// doc-test: skip
eval Classify {
  dataset: [
    { input: "hello", expected: "greeting" }
  ]
  threshold: 0.8
}
```

The body fields (`dataset`, `metric`, `threshold`) may appear in ANY
order (Naryad #508); each may appear at most once — a duplicate is a
loud parse error naming the field and its position. The `dataset`
field itself is REQUIRED (an explicitly empty `dataset: []` stays the
legal PASS-by-convention case).

### Conversation

```mlog
// doc-test: skip
conversation {
  ttl: 1800,
  max_messages: 50,
  compress_after: 20
}
```

The body fields (`ttl`, `max_messages`, `compress_after`) may appear
in ANY order (Naryad #508); each may appear at most once — a duplicate
is a loud parse error naming the field and its position.

### LLM Config

The body fields (`providers`, `default_model`, `failover`,
`circuit_breaker`, `timeout`, `max_tokens`, `temperature`) may appear
in ANY order, comma-separated (Naryad #490); each may appear at most
once — a duplicate is a loud parse error naming the field and its
position. An empty body is valid (the env-var fallback applies).

```mlog
// doc-test: skip
llm {
  providers: [
    { alias: main, provider: openai, key: env("OPENAI_KEY") }
  ],
  default_model: "main",
  timeout: 30
}
```

## Statements

### Let Binding

```mlog
pattern Demo() -> String {
  let x = 42.0
  let name = if x > 10.0 then "big" else "small"
  return name
}
```

### Assignment

```mlog
// doc-test: skip
x = 10.0
```

### Each Loop

```mlog
pattern Demo() -> String {
  let items = ["alpha", "beta", "gamma"]
  each item in items {
    print(item)
  }
  return "done"
}
```

### Each With Index

```mlog
pattern Demo() -> String {
  let items = ["alpha", "beta", "gamma"]
  each i, item in items {
    print(to_string(i) + ": " + item)
  }
  return "done"
}
```

### While Loop

```mlog
pattern Demo() -> Float {
  let mut count = 0.0
  while count < 10.0 {
    count = count + 1.0
  }
  return count
}
```

### Break / Continue

```mlog
pattern Demo() -> String {
  let items = ["alpha", "beta", "stop", "gamma"]
  each item in items {
    if item == "stop" then { break }
    if item == "skip" then { continue }
    print(item)
  }
  return "done"
}
```

### If-Else Block

```mlog
pattern Demo() -> String {
  let x = 15.0
  if x > 10.0 {
    print("big")
  } else if x > 5.0 {
    print("medium")
  } else {
    print("small")
  }
  return "done"
}
```

### If-Then-Else Expression

```mlog
pattern Demo() -> String {
  let score = 95.0
  let label = if score >= 90.0 then "A" else "B"
  return label
}
```

### Match

```mlog
pattern Demo() -> String {
  let command = "start"
  match command {
    "start" then { print("starting") }
    starts_with "stop" then { print("stopping") }
    contains "help" then { print("helping") }
    > 100.0 then { print("too big") }
    else { print("unknown") }
  }
  return command
}
```

### Return

```mlog
pattern Demo() -> String {
  let result = "done"
  return result
}
```

### Try

```mlog
pattern risky_operation() -> String {
  return "ok"
}

pattern Demo() -> String {
  let result = try risky_operation()
  return result
}
```

## Expressions

| Expression | Example | Description |
|-----------|---------|-------------|
| String literal | `"hello"` | Double-quoted string, supports `\" \\ \n \t \r` |
| Float literal | `42.0`, `3.14`, `-1.0` | All numbers are Float |
| Bool literal | `true`, `false` | Boolean values |
| Identifier | `greeting` | Reference to a variable |
| Field access | `msg.text` | Access struct field |
| Function call | `upper(s)` | Invoke a pattern or builtin |
| Qualified call | `str.trim(s)` | Module-qualified call |
| Binary op | `a + b`, `a == b` | Arithmetic, comparison |
| Unary minus | `-x` | Negation |
| Index access | `list[0]` | List index |
| If-else | `if c then a else b` | Ternary expression |
| List literal | `[1.0, 2.0, "three"]` | Heterogeneous list |
| Struct literal | `{ name: "Alice", age: 25.0 }` | Named fields |
| Block if/else | `if c { ... } else { ... }` | Block if as expression (all 3 backends) |
| Try | `try expr` | Error-catching expression (interpreter only; VM: Unit placeholder) |

## Data Types

| Type | Description |
|------|-------------|
| `String` | UTF-8 string |
| `Float` | All numbers (no separate Int) |
| `Bool` | `true` / `false` |
| `List` | Heterogeneous list |
| `Struct` | Named fields |
| `Html` | Opaque: auto-escaped, XSS-safe |
| `Query` | Opaque: parameterized SQL |
| `Secret` | Opaque: cannot be printed |
| `Encrypted` | Opaque: encrypted data |
| `Hash` | Opaque: password hashes |
| `Session` | Opaque: session token |
| `Unit` | Null/void |
| `Fluid` | Probabilistic superposition |

## File Conventions

- Source files: `.mlog`
- Bytecode files: `.mbc`
- Project manifest: `mlog.toml`
- Lock file: `mlog.lock`
- Standard library: `std/*.mlog`

## Planned Syntax (not yet in the grammar)

- `provenance { mark_outputs, schemes, sign_key, verify_inbound }` —
  the artifact-provenance declaration is PLANNED, not part of the
  grammar yet (docs/spec/artifact-provenance.md v0.2; ADR-0243). The
  grammar decision rides the provenance-verify naryad (№1149); do not
  use it in programs — the language rejects it today.