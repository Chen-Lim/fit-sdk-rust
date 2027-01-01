# Changelog

## 0.3.1

Garmin FIT SDK `v21.225.0` profile update and runtime decoder parity fixes.
Fully backward-compatible with `0.3.0` (all profile enums are `#[non_exhaustive]`
and no public API signatures changed).

### Added

- **FIT Profile upgraded from `v21.200` to `v21.225.0`**: synced all profile
  additions across Garmin FIT SDK `21.200.0`–`21.225.0`, including:
  - 4 new messages / `MesgNum` variants: `battery` (104),
    `tsb_sonar_message_event` (364), `tsb_settings` (365), and
    `tsb_diver_config` (366).
  - 19 new `#[non_exhaustive]` enum types (12 climbing grading scales,
    `split_status`, `sonar_*`, `dive_section_type`, `apnea_discipline`).
  - 150 new enum values across 34 existing types (13 manufacturers, 36
    `garmin_product` models including FR970/FR570 and Descent X50i/X30/X30i,
    `workout_equipment::lifting_blocks`, `exercise_category::custom`, and new
    exercise names).
  - New and updated fields across 11 existing messages (`session`, `lap`,
    `record`, `weight_scale`, `monitoring`, `length`, `segment_lap`,
    `barometer_data`, `split`, `split_summary`, `hsa_wrist_temperature_data`),
    including `enhanced_temperature` / `enhanced_{min,max,avg}_temperature`
    fields and their `sint8` temperature component mappings.
- **Default encoder profile version**: `Encoder::new()` and
  `EncoderBuilder::new()` now write `profile_version = 21225` in file headers.

### Fixed

- **Explicit accumulated field preservation (`21.225.0`)**: when a message
  contains both an explicit accumulated target field and its component field
  (e.g. `record.total_cycles` alongside `record.cycles`, in either field order),
  the typed decoder now preserves the explicit value instead of overwriting it
  with component expansion or triggering bogus accumulator rollover.
- **Malformed developer field handling (`21.225.0`)**: skipped malformed
  developer fields whose `field_description` carries an unsupported
  `fit_base_type_id`, whose wire size is zero, or whose wire size is not a
  multiple of the base type's element stride, while allowing subsequent
  messages to decode cleanly with zero errors.
- **IEEE 754 `NaN` float invalid detection**: treated any `NaN` `float32` /
  `float64` element as invalid (matching Garmin's SDK) rather than only the
  all-ones bit pattern.

### Changed

- **Retired `fit-codegen` / `build.rs`**: removed `build.rs` and stale
  `Profile.xlsx` / `fit-codegen` references; profile definitions under
  `src/profile/generated/` are now maintained directly in-repo.
- **CI (MSRV 1.77)**: pinned `thiserror = "=2.0.24"` in the ephemeral MSRV 1.77
  CI job so upstream `thiserror >= 2.0.30` (requiring rustc 1.81+) does not
  break Rust 1.77 verification.

## 0.3.0

Garmin JavaScript SDK (`@garmin/fitsdk`) parity release and encoder/decoder hardening.

### Breaking

- **`FitError` gained new variants**: `InvalidOptions(&'static str)`,
  `EmbeddedNullInString`, and `SegmentTooLarge(usize)`. Callers performing
  exhaustive `match` expressions on `FitError` will need to handle these
  variants (or add a wildcard arm).
- **MSRV bumped to Rust 1.77**: updated `rust-version` from `1.75` to `1.77`
  to match current `thiserror 2.0` upstream requirements.
- **Stricter validation**: `DecodeMode::Normal` now verifies the trailing
  2-byte file CRC and rejects records overrunning `data_size`; `Encoder` now
  rejects strings containing embedded NUL (`0x00`) bytes instead of silently
  truncating them.

### Added

- **`DecodeMode::{Normal, SkipHeader, DataOnly}`**: added `Decoder::with_mode`,
  `Decoder::mode`, and `DecoderBuilder::decode_mode` for headerless /
  data-only streams, along with option conflict validation
  (`FitError::InvalidOptions`).

### Fixed

- **Profile metadata parity**: fixed `battery_level`/`cycles` components and
  units in `src/profile/generated/messages.rs`, and marked `total_cycles` as
  accumulated.
- **Decoder conformance & robustness**: synthesized `timestamp` (`fdn 253`) on
  compressed-timestamp records even when missing from the definition, rejected
  records overrunning `data_size`, verified trailing 2-byte file CRC during
  `DecodeMode::Normal` decoding, avoided single-element `Vec` allocations on
  scalar values, and handled zero-length/enum edge cases in `decode_memo_glob`.
- **Typed decoder & HR merge parity**: aligned SubField/component priority,
  parent scale suppression for multi-component containers, accumulator seeding
  and rollover handling (`0x400000`), uint8z invalid checks, and big-endian /
  signed-offset developer-field decoding with Garmin's JavaScript SDK.
- **Encoder hardening**: resolved SubFields during wire encoding, suppressed
  multi-component parent scale/offset, set the protocol endian-ability bit
  (`0x80`) on multi-byte `BaseType` definitions, replaced `expect` in segment
  emission with `FitError::SegmentTooLarge`, fixed `u8` wire-size overflow on
  >31 `u64` / >63 `u32` arrays, clamped out-of-range integers to protocol invalid
  sentinels in `encode_int`, and rejected embedded NUL bytes in strings with
  `FitError::EmbeddedNullInString`.

## 0.2.1

First crates.io release. Carries one small breaking change from `0.2.0`
that was merged before publishing.

### Breaking

- **`Value::Enum` now carries `Cow<'static, str>`** so that names returned
  from the static Profile dispatcher stay zero-allocation while
  developer-defined enum values can still own a runtime `String`.
  Consumers construct with `Value::Enum("activity".into())` (works for
  both `&'static str` and `String`); read via the `Deref<Target=str>`
  impl (`s.is_empty()`, `&s[..]`, `&*s`). Pattern-match against the
  variant by value (`Value::Enum(Cow::Borrowed("activity"))` or just
  `matches!(&v, Value::Enum(s) if s == "activity")`).

### Fixed

- Integration tests that broke alongside the `Value::Enum` change now build
  and pass under `cargo test --all-targets`.
- `Cargo.toml`: `license` switched from `GPL-3.0` to `Apache-2.0`,
  `repository` corrected to `github.com/Chen-Lim/fit-sdk-rust`.
- `README.md`: install snippet updated to `fit-sdk-rust = "0.2"`,
  added a note that the crate exposes the library as `fit`.

### Known issues

These were documented in the in-repo code review (`code-review-report.html`)
at `0.2.1` release time (all four have since been resolved in `0.3.0`):

- Encoder array wire-size overflow on > 31 element `u64` / > 63 element
  `u32` arrays (fixed in `0.3.0`).
- `Encoder::encode_int` silently wraps integer values exceeding the wire
  type's range (fixed in `0.3.0`).
- Strings with embedded NUL bytes silently truncate on round-trip (fixed
  in `0.3.0`).
- `decode_memo_glob` can panic on `Value::Array([Value::Bytes(empty)])`
  (fixed in `0.3.0`).

## 0.2.0

Performance + API tightening pass. **Breaking changes throughout the public
surface**; bump major early while there are no known production consumers.

### Breaking

- **`RawValue` split into Scalar / Array variants.** Each numeric base type
  now has both a stack-only `*Scalar(T)` variant (~95% of fields) and a
  heap-boxed `*Array(Box<[T]>)` variant. `String` is `Box<str>`, `Byte` is
  `Box<[u8]>`. Pattern matches that previously used
  `RawValue::UInt32(vec![x])` must change to `RawValue::U32Scalar(x)`.
  Helper accessors (`as_u8`, `as_u16`, `as_u32`, `as_str`,
  `scalar_u64`, `scalar_f64`, `to_f64s`) handle both shapes.
- **`RawMessage` and `RawDevField` are now generic over a lifetime `'a`.**
  Developer-field bytes are borrowed from the input slice as
  `Cow<'a, [u8]>`, eliminating a per-message heap allocation. Use
  `RawMessage::into_owned()` / `RawDevField::into_owned()` to detach.
- **`MessageDefinition::fields` / `dev_fields` are now `SmallVec`** with
  inline capacity 48 / 8. Cloning a definition no longer allocates in the
  common case.
- **`FitError::FieldTooLarge` is now a struct variant** carrying
  `{ kind: FieldTooLargeKind, size: usize }` instead of an owned `String`.
  Removes the only heap-pointed payload from `FitError`.
- **`chrono` is now an optional default feature.** Build with
  `--no-default-features` to drop the dependency. Without `chrono`,
  `Value::DateTime` carries the raw FIT epoch seconds (`u32`) instead of
  `chrono::DateTime<Utc>`, and `merge_heart_rates` is unavailable.

### Performance

- `Decoder::decode_data` no longer clones two `Vec`s per message. The whole
  `MessageDefinition` is `memcpy`'d once on the stack (~256B inline with
  `SmallVec`). For a typical 16-slot table this fits in ~4KB — well within
  L1d.
- Developer-field bytes are zero-copy borrows from the input buffer
  (`Cow::Borrowed`) — no per-message `to_vec()`.
- Scalar fields (the vast majority) decode with no heap allocation.

### Added

- `smallvec = "1.13"` dependency (with `const_generics` feature).
- `RawValue::scalar_u64` / `scalar_f64` / `to_f64s` accessors that work
  uniformly across Scalar and Array variants.
- `RawMessage::into_owned` / `RawDevField::into_owned`.
- `error::FieldTooLargeKind` enum.
