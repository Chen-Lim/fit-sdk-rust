//! Regression and parity tests for Garmin FIT SDK runtime fixes up to `21.225.0`.
//!
//! Covers:
//! 1. Explicit accumulated field decoded alongside its component field in either
//!    field order (FIT SDK `21.225.0`), plus follow-up accumulator continuity
//!    without bogus wraparound.
//! 2. Malformed developer field definitions (FIT SDK `21.225.0`): size not a
//!    multiple of 2-byte/4-byte base type, zero size, and unsupported
//!    `fit_base_type_id`.
//! 3. IEEE 754 Float32/Float64 `NaN` invalid handling in scalars and arrays
//!    (FIT SDK `21.223.0`).

use fit::{crc16, Decoder, Encoder, Field, FieldKind, Message, Value};

/// Build a valid 14-byte-header + CRC FIT file from raw record bytes.
fn build_fit_file(data_section: &[u8]) -> Vec<u8> {
    let data_size = data_section.len() as u32;
    let mut header = Vec::with_capacity(14);
    header.push(0x0E); // header size = 14
    header.push(0x20); // protocol version 2.0
    header.extend_from_slice(&1000u16.to_le_bytes()); // profile version
    header.extend_from_slice(&data_size.to_le_bytes());
    header.extend_from_slice(b".FIT");
    let header_crc = crc16(&header[..12]);
    header.extend_from_slice(&header_crc.to_le_bytes());

    let mut file = Vec::with_capacity(header.len() + data_section.len() + 2);
    file.extend_from_slice(&header);
    file.extend_from_slice(data_section);
    let file_crc = crc16(&file);
    file.extend_from_slice(&file_crc.to_le_bytes());
    file
}

/// Build a little-endian Definition message.
fn mesg_definition(
    local_num: u8,
    global_mesg_num: u16,
    field_defs: &[[u8; 3]],
    dev_field_defs: &[[u8; 3]],
) -> Vec<u8> {
    let dev_flag = if dev_field_defs.is_empty() {
        0x00
    } else {
        0x20
    };
    let mut out = Vec::new();
    out.push(0x40 | (local_num & 0x0F) | dev_flag);
    out.push(0x00); // reserved
    out.push(0x00); // architecture: little-endian
    out.extend_from_slice(&global_mesg_num.to_le_bytes());
    out.push(field_defs.len() as u8);
    for fd in field_defs {
        out.extend_from_slice(fd);
    }
    if !dev_field_defs.is_empty() {
        out.push(dev_field_defs.len() as u8);
        for dfd in dev_field_defs {
            out.extend_from_slice(dfd);
        }
    }
    out
}

/// Extract the raw FIT timestamp u32 regardless of `chrono` feature state.
fn timestamp_fit_secs(msg: &Message) -> u32 {
    let field = msg.field("timestamp").expect("missing timestamp field");
    #[cfg(feature = "chrono")]
    {
        let dt = field.value.as_datetime().expect("expected Value::DateTime");
        u32::try_from(dt.timestamp() - fit::datetime::FIT_EPOCH_OFFSET_SECS)
            .expect("FIT epoch seconds fit in u32")
    }
    #[cfg(not(feature = "chrono"))]
    {
        match field.value {
            Value::DateTime(secs) => secs,
            Value::UInt(secs) => u32::try_from(secs).expect("fits in u32"),
            ref other => panic!("expected Value::DateTime(u32) or UInt, got {other:?}"),
        }
    }
}

// ────────────────────────────────────────────────────────────────────
// 1. FIT SDK 21.225.0: Accumulated field decoded alongside component field
// ────────────────────────────────────────────────────────────────────

#[test]
fn accumulated_field_alongside_component_field_in_both_orders_keeps_explicit_value() {
    // Matches Garmin FIT SDK 21.225.0 test:
    //   1) { cycles: 9, total_cycles: 19 } (component before accumulated)
    //   2) { total_cycles: 19, cycles: 9 } (accumulated before component)
    // Plus a follow-up record with only { cycles: 20 } and { cycles: 25 } and
    // an 8-bit rollover { cycles: 2 } verifying accumulator continuity from 19.
    let cases: &[(&str, Vec<Field>)] = &[
        (
            "component field decoded before accumulated field",
            vec![
                Field {
                    name: "cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 18 },
                    value: Value::UInt(9),
                    units: Some("cycles".into()),
                },
                Field {
                    name: "total_cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 19 },
                    value: Value::UInt(19),
                    units: Some("cycles".into()),
                },
            ],
        ),
        (
            "accumulated field decoded before component field",
            vec![
                Field {
                    name: "total_cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 19 },
                    value: Value::UInt(19),
                    units: Some("cycles".into()),
                },
                Field {
                    name: "cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 18 },
                    value: Value::UInt(9),
                    units: Some("cycles".into()),
                },
            ],
        ),
    ];

    for (label, first_fields) in cases {
        let messages = vec![
            Message {
                global_mesg_num: 20, // record
                name: "record",
                fields: first_fields.clone(),
            },
            Message {
                global_mesg_num: 20,
                name: "record",
                fields: vec![Field {
                    name: "cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 18 },
                    value: Value::UInt(20),
                    units: Some("cycles".into()),
                }],
            },
            Message {
                global_mesg_num: 20,
                name: "record",
                fields: vec![Field {
                    name: "cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 18 },
                    value: Value::UInt(25),
                    units: Some("cycles".into()),
                }],
            },
            Message {
                global_mesg_num: 20,
                name: "record",
                fields: vec![Field {
                    name: "cycles".into(),
                    kind: FieldKind::Standard { field_def_num: 18 },
                    value: Value::UInt(2),
                    units: Some("cycles".into()),
                }],
            },
        ];

        let encoded = Encoder::new().encode(&messages).expect("encode record");
        let (decoded, errors) = Decoder::builder(&encoded).build().read_all();
        assert!(errors.is_empty(), "{label}: unexpected errors: {errors:?}");
        assert_eq!(decoded.len(), 4, "{label}");

        // Record 0 keeps explicit total_cycles = 19 (not overwritten by cycles = 9
        // and not rolled over to 265).
        assert_eq!(
            decoded[0].field("cycles").unwrap().value,
            Value::UInt(9),
            "{label}: record 0 cycles"
        );
        assert_eq!(
            decoded[0].field("total_cycles").unwrap().value,
            Value::UInt(19),
            "{label}: record 0 total_cycles"
        );

        // Subsequent component-only records accumulate cleanly from seed 19:
        //   cycles=20 -> delta = (20 - 19) & 0xFF = 1  -> total_cycles = 20
        //   cycles=25 -> delta = (25 - 20) & 0xFF = 5  -> total_cycles = 25
        //   cycles=2  -> delta = (2  - 25) & 0xFF = 233 -> total_cycles = 258
        assert_eq!(
            decoded[1].field("total_cycles").unwrap().value,
            Value::UInt(20),
            "{label}: record 1 total_cycles"
        );
        assert_eq!(
            decoded[2].field("total_cycles").unwrap().value,
            Value::UInt(25),
            "{label}: record 2 total_cycles"
        );
        assert_eq!(
            decoded[3].field("total_cycles").unwrap().value,
            Value::UInt(258),
            "{label}: record 3 total_cycles after 8-bit rollover"
        );
    }
}

#[test]
fn explicit_distance_alongside_compressed_speed_distance_in_both_orders_seeds_scaled_accumulator() {
    // record.distance (fdn=5, scale=100) + record.compressed_speed_distance (fdn=8,
    // unpacks speed [scale=100, non-accumulated] and distance [12-bit, scale=16, accumulated]).
    // Explicit distance = 2.0m (raw 200) must be preserved (and seed the 1/16m accumulator
    // at 2.0 * 16 = 32), while non-accumulated speed / enhanced_speed still expand from
    // compressed_speed_distance, and a follow-up compressed_speed_distance record with
    // 12-bit distance = 48 (3.0m) accumulates cleanly to 3.0m.
    //
    // Pack speed=139 (0x08B) and distance=128 (0x080) into 3 bytes LSB-first:
    //   byte0 = 0x8B, byte1 = 0x00, byte2 = 0x08  -> speed=1.39, raw_dist=128 (8.0m)
    // Pack speed=249 (0x0F9) and distance=48 (0x030) into 3 bytes LSB-first:
    //   byte0 = 0xF9, byte1 = 0x00, byte2 = 0x03  -> speed=2.49, raw_dist=48 (3.0m)
    let csd_rec0: [u8; 3] = [0x8B, 0x00, 0x08];
    let csd_rec1: [u8; 3] = [0xF9, 0x00, 0x03];
    let dist_2m_raw: [u8; 4] = 200u32.to_le_bytes(); // 200 / 100 = 2.0m

    for (label, csd_first) in [
        ("compressed_speed_distance before distance", true),
        ("distance before compressed_speed_distance", false),
    ] {
        let mut data = Vec::new();
        let def0_fields = if csd_first {
            [[8, 3, 0x0D], [5, 4, 0x86]]
        } else {
            [[5, 4, 0x86], [8, 3, 0x0D]]
        };
        data.extend_from_slice(&mesg_definition(0, 20, &def0_fields, &[]));
        data.push(0x00);
        if csd_first {
            data.extend_from_slice(&csd_rec0);
            data.extend_from_slice(&dist_2m_raw);
        } else {
            data.extend_from_slice(&dist_2m_raw);
            data.extend_from_slice(&csd_rec0);
        }

        // Record 1: only compressed_speed_distance
        data.extend_from_slice(&mesg_definition(1, 20, &[[8, 3, 0x0D]], &[]));
        data.push(0x01);
        data.extend_from_slice(&csd_rec1);

        let fit_bytes = build_fit_file(&data);
        let (decoded, errors) = Decoder::builder(&fit_bytes).build().read_all();
        assert!(errors.is_empty(), "{label}: errors: {errors:?}");
        assert_eq!(decoded.len(), 2, "{label}");

        // Record 0: explicit distance = 2.0m preserved; speed & enhanced_speed = 1.39m/s expanded.
        let d0 = decoded[0]
            .field("distance")
            .unwrap()
            .value
            .as_f64()
            .unwrap();
        assert!(
            (d0 - 2.0).abs() < 1e-9,
            "{label}: expected distance=2.0, got {d0}"
        );
        let s0 = decoded[0].field("speed").unwrap().value.as_f64().unwrap();
        assert!(
            (s0 - 1.39).abs() < 1e-9,
            "{label}: expected speed=1.39, got {s0}"
        );
        let es0 = decoded[0]
            .field("enhanced_speed")
            .unwrap()
            .value
            .as_f64()
            .unwrap();
        assert!(
            (es0 - 1.39).abs() < 1e-9,
            "{label}: expected enhanced_speed=1.39, got {es0}"
        );

        // Record 1: seed was 32 (2.0m * 16); raw_dist=48 -> delta=16 -> acc=48 -> 48/16 = 3.0m.
        let d1 = decoded[1]
            .field("distance")
            .unwrap()
            .value
            .as_f64()
            .unwrap();
        assert!(
            (d1 - 3.0).abs() < 1e-9,
            "{label}: expected follow-up distance=3.0, got {d1}"
        );
    }
}

#[test]
fn invalid_explicit_accumulated_field_is_filled_by_component_expansion() {
    // When explicit total_cycles is wire-invalid (0xFFFF_FFFF) alongside valid cycles=9,
    // component expansion should populate total_cycles=9 rather than keeping Value::Invalid.
    let mut data = Vec::new();
    data.extend_from_slice(&mesg_definition(
        0,
        20, // record
        &[[18, 1, 0x02], [19, 4, 0x86]],
        &[],
    ));
    data.push(0x00);
    data.push(9u8);
    data.extend_from_slice(&u32::MAX.to_le_bytes());

    let fit_bytes = build_fit_file(&data);
    let (decoded, errors) = Decoder::builder(&fit_bytes).build().read_all();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].field("cycles").unwrap().value, Value::UInt(9));
    assert_eq!(
        decoded[0].field("total_cycles").unwrap().value,
        Value::UInt(9)
    );
}

// ────────────────────────────────────────────────────────────────────
// 2. FIT SDK 21.225.0: Malformed developer field definitions
// ────────────────────────────────────────────────────────────────────

/// Mirrors Garmin JS/Python SDK 21.225.0 `buildDevDataFit`:
/// developer_data_id (idx 0) + field_description (idx 0, fdn 1, `fit_base_type_id`)
/// + two session messages with timestamps 1000 and 2000 carrying the developer field.
fn build_dev_data_fit(fit_base_type_id: u8, dev_field_size: u8, dev_field_bytes: &[u8]) -> Vec<u8> {
    const UINT8: u8 = 0x02;
    const UINT32Z_ENDIAN: u8 = 0x0C | 0x80;

    let mut data = Vec::new();
    // Local 0: developer_data_id (207), field 3 = developer_data_index (uint8)
    data.extend_from_slice(&mesg_definition(0, 207, &[[3, 1, UINT8]], &[]));
    data.extend_from_slice(&[0x00, 0x00]);

    // Local 1: field_description (206), fields 0 (dev_idx), 1 (fdn), 2 (fit_base_type_id)
    data.extend_from_slice(&mesg_definition(
        1,
        206,
        &[[0, 1, UINT8], [1, 1, UINT8], [2, 1, UINT8]],
        &[],
    ));
    data.extend_from_slice(&[0x01, 0x00, 0x01, fit_base_type_id]);

    // Local 2: session (18), timestamp (253, uint32z) + dev field (fdn=1, size, dev_idx=0)
    data.extend_from_slice(&mesg_definition(
        2,
        18,
        &[[253, 4, UINT32Z_ENDIAN]],
        &[[1, dev_field_size, 0]],
    ));
    for timestamp in [1000u32, 2000u32] {
        data.push(0x02);
        data.extend_from_slice(&timestamp.to_le_bytes());
        data.extend_from_slice(dev_field_bytes);
    }

    build_fit_file(&data)
}

#[test]
fn malformed_developer_field_definitions_are_skipped_without_error() {
    // All 4 cases from Garmin FIT SDK 21.225.0 `Malformed developer field definitions`:
    let cases: &[(&str, u8, u8, &[u8])] = &[
        (
            "size is not a multiple of 2-byte base type (UINT16, size=3)",
            0x84, // UINT16 with endian bit
            3,
            &[0x01, 0x02, 0x03],
        ),
        (
            "size is not a multiple of 4-byte base type (UINT32, size=6)",
            0x86, // UINT32 with endian bit
            6,
            &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06],
        ),
        ("size is zero (UINT16, size=0)", 0x84, 0, &[]),
        (
            "unsupported base type (0x1F, size=2)",
            0x1F,
            2,
            &[0x01, 0x02],
        ),
    ];

    for &(label, base_type_id, size, bytes) in cases {
        let fit_bytes = build_dev_data_fit(base_type_id, size, bytes);
        let (messages, errors) = Decoder::builder(&fit_bytes).build().read_all();
        assert!(errors.is_empty(), "{label}: unexpected errors: {errors:?}");

        let sessions: Vec<_> = messages.iter().filter(|m| m.name == "session").collect();
        assert_eq!(sessions.len(), 2, "{label}: expected 2 session messages");
        assert_eq!(timestamp_fit_secs(sessions[0]), 1000, "{label}: session[0]");
        assert_eq!(timestamp_fit_secs(sessions[1]), 2000, "{label}: session[1]");

        for (i, session) in sessions.iter().enumerate() {
            let dev_count = session
                .fields
                .iter()
                .filter(|f| matches!(f.kind, FieldKind::Developer { .. }))
                .count();
            assert_eq!(
                dev_count, 0,
                "{label}: session[{i}] should skip malformed developer field, got {:?}",
                session.fields
            );
        }
    }
}

#[test]
fn valid_developer_field_alongside_malformed_developer_field_still_decodes() {
    const UINT8: u8 = 0x02;
    const UINT16_ENDIAN: u8 = 0x04 | 0x80;
    const UINT32Z_ENDIAN: u8 = 0x0C | 0x80;

    let mut data = Vec::new();
    // developer_data_id (idx 0)
    data.extend_from_slice(&mesg_definition(0, 207, &[[3, 1, UINT8]], &[]));
    data.extend_from_slice(&[0x00, 0x00]);

    // field_description: fdn 1 = UINT16 (will be malformed size=3), fdn 2 = UINT16 (valid size=2)
    data.extend_from_slice(&mesg_definition(
        1,
        206,
        &[[0, 1, UINT8], [1, 1, UINT8], [2, 1, UINT8]],
        &[],
    ));
    data.extend_from_slice(&[0x01, 0x00, 0x01, UINT16_ENDIAN]);
    data.extend_from_slice(&[0x01, 0x00, 0x02, UINT16_ENDIAN]);

    // session with both malformed fdn=1 (3 bytes) and valid fdn=2 (2 bytes = 1234)
    data.extend_from_slice(&mesg_definition(
        2,
        18,
        &[[253, 4, UINT32Z_ENDIAN]],
        &[[1, 3, 0], [2, 2, 0]],
    ));
    data.push(0x02);
    data.extend_from_slice(&1000u32.to_le_bytes());
    data.extend_from_slice(&[0xAA, 0xBB, 0xCC]); // malformed fdn=1
    data.extend_from_slice(&1234u16.to_le_bytes()); // valid fdn=2

    let fit_bytes = build_fit_file(&data);
    let (messages, errors) = Decoder::builder(&fit_bytes).build().read_all();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");

    let session = messages.iter().find(|m| m.name == "session").unwrap();
    let dev_fields: Vec<_> = session
        .fields
        .iter()
        .filter(|f| matches!(f.kind, FieldKind::Developer { .. }))
        .collect();
    assert_eq!(dev_fields.len(), 1);
    assert!(matches!(
        dev_fields[0].kind,
        FieldKind::Developer {
            field_def_num: 2,
            developer_data_index: 0,
        }
    ));
    assert_eq!(dev_fields[0].value, Value::UInt(1234));
}

// ────────────────────────────────────────────────────────────────────
// 3. FIT SDK 21.223.0: Float32 & Float64 NaN invalid handling
// ────────────────────────────────────────────────────────────────────

#[test]
fn float32_and_float64_nan_handling_in_scalars_and_arrays_matches_sdk_21_223() {
    // Use developer fields with Float32 (0x88) and Float64 (0x89) to test:
    //   - Single all-0xFF NaN -> Value::Invalid
    //   - Single canonical quiet NaN -> Value::Invalid
    //   - Array of only NaNs -> Value::Invalid
    //   - Array with mixed [1.5, NaN, 2.5] -> Value::Array([Float(1.5), Invalid, Float(2.5)])
    //   - Scaled array with mixed [1.5, NaN, 2.5] (scale=2) -> [Float(0.75), Invalid, Float(1.25)]
    const UINT8: u8 = 0x02;
    const FLOAT32_ENDIAN: u8 = 0x08 | 0x80;
    const FLOAT64_ENDIAN: u8 = 0x09 | 0x80;

    let f32_all_ff: [u8; 4] = [0xFF; 4];
    let f32_qnan: [u8; 4] = f32::NAN.to_le_bytes();
    let f32_1_5: [u8; 4] = 1.5f32.to_le_bytes();
    let f32_2_5: [u8; 4] = 2.5f32.to_le_bytes();

    let f64_all_ff: [u8; 8] = [0xFF; 8];
    let f64_qnan: [u8; 8] = f64::NAN.to_le_bytes();
    let f64_1_5: [u8; 8] = 1.5f64.to_le_bytes();
    let f64_2_5: [u8; 8] = 2.5f64.to_le_bytes();

    let mut data = Vec::new();
    // developer_data_id (idx 0)
    data.extend_from_slice(&mesg_definition(0, 207, &[[3, 1, UINT8]], &[]));
    data.extend_from_slice(&[0x00, 0x00]);

    // field_description (fdn 0..=4: f32 unscaled, f64 unscaled, f32 scaled=2)
    data.extend_from_slice(&mesg_definition(
        1,
        206,
        &[
            [0, 1, UINT8], // dev_idx
            [1, 1, UINT8], // fdn
            [2, 1, UINT8], // fit_base_type_id
            [6, 1, UINT8], // scale
        ],
        &[],
    ));
    data.extend_from_slice(&[0x01, 0, 0, FLOAT32_ENDIAN, 1]); // fdn 0: f32 single all-0xFF
    data.extend_from_slice(&[0x01, 0, 1, FLOAT32_ENDIAN, 1]); // fdn 1: f32 single qNaN
    data.extend_from_slice(&[0x01, 0, 2, FLOAT32_ENDIAN, 1]); // fdn 2: f32 all-NaN array
    data.extend_from_slice(&[0x01, 0, 3, FLOAT32_ENDIAN, 1]); // fdn 3: f32 mixed array
    data.extend_from_slice(&[0x01, 0, 4, FLOAT32_ENDIAN, 2]); // fdn 4: f32 mixed scaled array
    data.extend_from_slice(&[0x01, 0, 5, FLOAT64_ENDIAN, 1]); // fdn 5: f64 single all-0xFF
    data.extend_from_slice(&[0x01, 0, 6, FLOAT64_ENDIAN, 1]); // fdn 6: f64 single qNaN
    data.extend_from_slice(&[0x01, 0, 7, FLOAT64_ENDIAN, 1]); // fdn 7: f64 all-NaN array
    data.extend_from_slice(&[0x01, 0, 8, FLOAT64_ENDIAN, 1]); // fdn 8: f64 mixed array

    data.extend_from_slice(&mesg_definition(
        2,
        18, // session
        &[],
        &[
            [0, 4, 0],
            [1, 4, 0],
            [2, 8, 0],
            [3, 12, 0],
            [4, 12, 0],
            [5, 8, 0],
            [6, 8, 0],
            [7, 16, 0],
            [8, 24, 0],
        ],
    ));
    data.push(0x02);
    // fdn 0: single f32 all-0xFF
    data.extend_from_slice(&f32_all_ff);
    // fdn 1: single f32 qNaN
    data.extend_from_slice(&f32_qnan);
    // fdn 2: array of two f32 NaNs
    data.extend_from_slice(&f32_all_ff);
    data.extend_from_slice(&f32_qnan);
    // fdn 3: [1.5, NaN, 2.5]
    data.extend_from_slice(&f32_1_5);
    data.extend_from_slice(&f32_all_ff);
    data.extend_from_slice(&f32_2_5);
    // fdn 4: scaled [1.5, NaN, 2.5] (scale=2 -> [0.75, Invalid, 1.25])
    data.extend_from_slice(&f32_1_5);
    data.extend_from_slice(&f32_all_ff);
    data.extend_from_slice(&f32_2_5);
    // fdn 5: single f64 all-0xFF
    data.extend_from_slice(&f64_all_ff);
    // fdn 6: single f64 qNaN
    data.extend_from_slice(&f64_qnan);
    // fdn 7: array of two f64 NaNs
    data.extend_from_slice(&f64_all_ff);
    data.extend_from_slice(&f64_qnan);
    // fdn 8: [1.5, NaN, 2.5]
    data.extend_from_slice(&f64_1_5);
    data.extend_from_slice(&f64_all_ff);
    data.extend_from_slice(&f64_2_5);

    let fit_bytes = build_fit_file(&data);
    let (messages, errors) = Decoder::builder(&fit_bytes).build().read_all();
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");

    let session = messages.iter().find(|m| m.name == "session").unwrap();
    let dev_val = |fdn: u8| -> &Value {
        &session
            .fields
            .iter()
            .find(|f| {
                matches!(
                    f.kind,
                    FieldKind::Developer {
                        field_def_num,
                        developer_data_index: 0,
                    } if field_def_num == fdn
                )
            })
            .unwrap_or_else(|| panic!("missing dev field fdn={fdn}"))
            .value
    };

    assert_eq!(dev_val(0), &Value::Invalid, "f32 single all-0xFF");
    assert_eq!(dev_val(1), &Value::Invalid, "f32 single qNaN");
    assert_eq!(dev_val(2), &Value::Invalid, "f32 all-NaN array");
    assert_eq!(
        dev_val(3),
        &Value::Array(vec![Value::Float(1.5), Value::Invalid, Value::Float(2.5)]),
        "f32 mixed array"
    );
    assert_eq!(
        dev_val(4),
        &Value::Array(vec![Value::Float(0.75), Value::Invalid, Value::Float(1.25),]),
        "f32 scaled mixed array"
    );
    assert_eq!(dev_val(5), &Value::Invalid, "f64 single all-0xFF");
    assert_eq!(dev_val(6), &Value::Invalid, "f64 single qNaN");
    assert_eq!(dev_val(7), &Value::Invalid, "f64 all-NaN array");
    assert_eq!(
        dev_val(8),
        &Value::Array(vec![Value::Float(1.5), Value::Invalid, Value::Float(2.5)]),
        "f64 mixed array"
    );
}
