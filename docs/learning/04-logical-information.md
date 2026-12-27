# Step X3: `logical` and `information`

Files:
- `src/logical/`: `Boolish`, `And`, `Or`, `Not`, `Xor`, `True`, `False`, `If`, `Ifs`, `Switch`,
  `IfError`, `IfNA`
- `src/information/`: `IsBlank`, `IsNumber`, `IsText`, `IsNonText`, `IsLogical`, `IsError`,
  `IsErr`, `IsNa`, `N`, `NA`, `Type`, `ErrorType`, `IsEven`, `IsOdd`
- `src/go/any.rs`: what a value becomes after a trip through Go's `any`
- uexl-rs `xlib-ffi/cases/logical.jsonl`: the first curated cases

The first real step: 26 functions, about 300 lines of Go, all about Go's `any`. Every one
matched all its recorded vectors on the first run. Then the differential test found a
difference the vectors had never tried.

## 1. A Go type switch is a Rust `match`

Go's `any` is an interface: a value plus its dynamic type. xlib asks for the type with a type
switch:

```go
func Boolish(v any) bool {
	if v == nil { return false }
	switch x := v.(type) {
	case bool:    return x
	case int:     return x != 0
	case float64: return x != 0
	case string:  return len(x) > 0
	case []any:   return len(x) > 0
	// ...
	default:      return true
	}
}
```

In xrs the same value is a [`Value`] enum, and each Go type is a variant, so the type switch
becomes a `match`:

```rust
match v {
    Value::Null => false,
    Value::Bool(b) => *b,
    Value::Int(i) => *i != 0,
    Value::Number(f) => *f != 0.0,
    Value::Str(s) => !s.is_empty(),
    Value::Array(a) => !a.is_empty(),
    Value::Map(m) => !m.is_empty(),
    Value::DateTime(_) | Value::Error { .. } | Value::Other { .. } => true,
}
```

There's one difference worth having. Go's `default:` silently covers types nobody thought
of, but Rust's `match` must name every variant (or use `_`). Listing the `default` cases out
(`DateTime`, `Error`, `Other`) means a variant added to `Value` later makes this a compile
error instead of a silent `true`.

Go's cases for `int64`, `[]float64`, `[]int` and `[]string` have no arm here. No `Value`
becomes one of those Go types (`Int` is Go `int`, `Array` is `[]any`), so those branches
can't run, whether in xlib called through the `xlib` crate or in xrs.

### Which errors are `*core.Error`

`Value::Error` stands for two Go types: a `*core.Error` (xlib's own, with a code) and a plain
`error` from `errors.New`, which has no code. The code tells them apart: a plain error has
`ErrorCode::Unspecified`. So Go's

```go
if e, ok := v.(*core.Error); ok {
	return e.Code == core.ErrCodeOutOfRange || e.Code == core.ErrCodeInvalidInput
}
return false
```

becomes a pattern with a guard, and a plain error falls through to `false` because its code
matches neither:

```rust
matches!(v, Value::Error { code, .. } if na_like(code))
```

## 2. Pairs without indexing

`Ifs` and `Switch` walk their arguments in pairs, with a possible odd default at the end. Go
indexes (`args[i*2]`, `args[i*2+1]`, `args[n-1]`), which would panic on a bad index. xrs
denies `clippy::indexing_slicing`, so it uses `chunks_exact(2)`, which yields whole pairs and
keeps the leftover:

```rust
let pairs = args.chunks_exact(2);
let default = pairs.remainder().first();     // the odd last argument, if any
for pair in pairs {
    if let [cond, res] = pair && truthy(cond) {
        return Ok(through_go(res));
    }
}
Ok(default.map(through_go).unwrap_or_default())   // Value::default() is Null, Go's nil
```

`if let [cond, res] = pair && …` is a *let chain*, new in Rust 2024: a pattern match and a
condition in one `if`. The slice pattern `[cond, res]` can't fail here, since
`chunks_exact(2)` only yields slices of length 2, but writing it as a pattern lets the
compiler check that instead of an index.

## 3. `Switch` compares like Go, quirks included

```go
case float64:
	if y, ok := b.(float64); ok { return x == y }
	if y, ok := b.(int); ok     { return x == float64(y) }
	...
}
return fmt.Sprintf("%v", a) == fmt.Sprintf("%v", b)
```

Each typed branch *returns* as soon as `b`'s type fits it, and only otherwise falls through
to comparing the printed text. In Rust that's a `match` on the pair `(a, b)` that gives
`Some(answer)` for the typed cases and `None` for the rest:

```rust
let typed = match (a, b) {
    (Value::Number(x), Value::Number(y)) => Some(x == y),
    (Value::Number(x), Value::Int(y)) => Some(*x == *y as f64),
    // ...
    _ => None,
};
typed.unwrap_or_else(|| value_v(a) == value_v(b))
```

The consequences are now curated vectors:
- `Switch(NaN, NaN, …)` doesn't match: float against float uses `==`, and `NaN != NaN`, even
  though both print as `NaN`.
- `Switch("2.5", 2.5, …)` does match: no typed branch fits a string and a float, and both
  print as `2.5`.
- `Switch(3, 3.0, …)` matches: `int` against `float64` compares as floats.

`value_v` is X1a's port of Go's `%v`.

## 4. What the differential test found: maps through Go

The first differential run failed on five functions at once:

```
logical.If:
  go:  {"ok":[[{"map":[["a",null]]}]]}
  xrs: {"ok":[[{"map":[["a",null],["a",null]]}]]}
```

`If` just returns one of its arguments, so how could Go change it? Because the `xlib` crate
gives Go a real Go value. A `Value::Map` becomes a `map[string]any`, and a Go map can't hold
a key twice (`m[k] = v` overwrites, so the last value wins) and has no order (the crate sorts
keys when it converts a map back). A function that returns its argument hands back the
*Go* map: deduplicated and sorted, at any depth.

xrs has no such trip, so `src/go/any.rs` applies the same normalisation where Go would:

```rust
pub(crate) fn go_map(pairs: &[(String, Value)]) -> BTreeMap<&str, &Value> {
    pairs.iter().map(|(k, v)| (k.as_str(), v)).collect()
}
```

Collecting into a `BTreeMap` does both jobs: inserting a key again replaces its value (the
last wins, as in Go), and iteration is in key order. Go sorts strings by bytes, and so does
Rust's `str` ordering. `through_go` applies that recursively, and `If`, `Ifs`, `Switch`,
`IfError` and `IfNA` pass their result through it. Go's `%v` prints the deduplicated map too,
so `write_value_v` uses `go_map` as well. Otherwise `Switch` on a map with a repeated key
would compare different text.

The grid in `cmd/vectors` never passes a map with a repeated or unsorted key, so the
vectors couldn't catch this. Proptest found it, and shrinking reduced it to a one-key map
repeated twice.

## 5. Making the finding permanent

The shrunk cases went into uexl-rs `xlib-ffi/cases/logical.jsonl`, with six more for
`Switch`'s comparisons, and `cmd/vectors` recorded Go's answers. That exposed a bug in the
recorder: it wrote back the arguments *after* Go had decoded them, which normalised exactly
the maps the cases were about. It now writes a curated case's arguments as written.

After the fix, 530,000 random calls (26 functions, 5 seeds × 4,096 cases each) all match Go.

## 6. Two adjustments to the plan

- **The coverage floor.** A function needs 3 successful vectors before it counts as ported.
  But `True()`, `False()` and `NA()` take no arguments, so there is only one possible call,
  and the recorder rightly refuses duplicates. The gate now asks for one vector when a
  function has no parameters. It reads the parameter list from `PARAMS`, the table X2 added
  to `dispatch_gen.rs`.
- **PR #33 does touch these packages.** It gives `NA()` a code of its own,
  `not-available`, where `4740c9c` borrowed `out-of-range`. X3 first matched the old
  vectors; after the re-record from #33 (just before X4), `na`, `na_like`, `error_type`
  and `if_na` gained `ErrorCode::NotAvailable`, four lines in all, and the gate and the
  differential test passed again.
