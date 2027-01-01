//! Integration tests verifying FIT Profile v21.225.0 additions, component
//! mappings, and default encoder profile_version (21225).

use std::borrow::Cow;

use fit::profile::generated::types::{
    base_type_for_type_name, enum_str_by_value, enum_value_by_str, ActivityType, ApneaDiscipline,
    BenchPressExerciseName, BrazilianGradingScale, BritishAdjectivalGradingScale,
    BritishTechnicalGradingScale, ClimbGradingScale, DankyuGradingScale, DiveSectionType,
    EwbankGradingScale, ExerciseCategory, File, FontGradingScale, FrenchGradingScale,
    GarminProduct, Manufacturer, SaxonGradingScale, SonarHeading, SonarMessageSource,
    SonarMessageType, SonarPacketId, SplitStatus, SubSport, UiaaGradingScale, VerminGradingScale,
    WorkoutEquipment, YdsGradingScale,
};
use fit::profile::{mesg_info_by_num, MesgNum};
use fit::{BaseType, Decoder, Encoder, Field, FieldKind, FileHeader, Message, Value};

#[test]
fn new_mesg_nums_round_trip_and_resolve_mesg_info() {
    let cases = [
        (MesgNum::Battery, 104u16, "battery"),
        (
            MesgNum::TsbSonarMessageEvent,
            364,
            "tsb_sonar_message_event",
        ),
        (MesgNum::TsbSettings, 365, "tsb_settings"),
        (MesgNum::TsbDiverConfig, 366, "tsb_diver_config"),
    ];

    for (variant, num, name) in cases {
        assert_eq!(variant as u16, num);
        assert_eq!(variant.as_str(), name);
        assert_eq!(MesgNum::from_value(num), Some(variant));
        assert_eq!(MesgNum::from_str(name), Some(variant));
        assert_eq!(MesgNum::from_name(name), Some(variant));
        assert_eq!(enum_str_by_value("mesg_num", num as u64), Some(name));
        assert_eq!(enum_value_by_str("mesg_num", name), Some(num as u64));

        let info = mesg_info_by_num(num).expect("new message should have MesgInfo");
        assert_eq!(info.name, name);
        assert!(!info.fields.is_empty());
    }
}

#[test]
fn new_enum_types_round_trip_and_lookup() {
    // Climb grading scales (12 enum types)
    assert_eq!(ClimbGradingScale::Yds.as_str(), "yds");
    assert_eq!(
        ClimbGradingScale::from_str("dankyu"),
        Some(ClimbGradingScale::Dankyu)
    );
    assert_eq!(YdsGradingScale::_51.as_str(), "5_1");
    assert_eq!(YdsGradingScale::from_str("5_1"), Some(YdsGradingScale::_51));
    assert_eq!(UiaaGradingScale::IVMinus.as_str(), "IV_minus");
    assert_eq!(
        UiaaGradingScale::from_str("IV_minus"),
        Some(UiaaGradingScale::IVMinus)
    );
    assert_eq!(FrenchGradingScale::_4a.as_str(), "4a");
    assert_eq!(
        FrenchGradingScale::from_str("4a"),
        Some(FrenchGradingScale::_4a)
    );
    assert_eq!(BritishAdjectivalGradingScale::VD.as_str(), "VD");
    assert_eq!(BritishTechnicalGradingScale::_4a.as_str(), "4a");
    assert_eq!(EwbankGradingScale::_4.as_str(), "4");
    assert_eq!(BrazilianGradingScale::_3c.as_str(), "3c");
    assert_eq!(SaxonGradingScale::IV.as_str(), "IV");
    assert_eq!(VerminGradingScale::V0.as_str(), "v0");
    assert_eq!(FontGradingScale::_4Plus.as_str(), "4_plus");
    assert_eq!(DankyuGradingScale::_7Kyuu.as_str(), "7_kyuu");

    // Split / sonar / dive enums (7 enum types)
    assert_eq!(SplitStatus::ClimbCompleted.as_str(), "climb_completed");
    assert_eq!(
        SplitStatus::from_value(3),
        Some(SplitStatus::ClimbCompleted)
    );
    assert_eq!(SonarPacketId::T1PressureDepth.as_str(), "t1_pressure_depth");
    assert_eq!(SonarHeading::NorthEast.as_str(), "north_east");
    assert_eq!(
        SonarMessageType::EmergencyMessage.as_str(),
        "emergency_message"
    );
    assert_eq!(SonarMessageSource::Watch.as_str(), "watch");
    assert_eq!(DiveSectionType::Hang.as_str(), "hang");
    assert_eq!(
        ApneaDiscipline::ConstantWeightWithFins.as_str(),
        "constant_weight_with_fins"
    );

    // Dynamic lookup tables (enum_str_by_value / enum_value_by_str / base_type_for_type_name)
    let new_type_checks = [
        ("climb_grading_scale", 0u64, "yds"),
        ("yds_grading_scale", 0, "5_1"),
        ("uiaa_grading_scale", 0, "I"),
        ("french_grading_scale", 3, "4a"),
        ("british_adjectival_grading_scale", 0, "M"),
        ("british_technical_grading_scale", 0, "1"),
        ("ewbank_grading_scale", 0, "4"),
        ("brazilian_grading_scale", 2, "3c"),
        ("saxon_grading_scale", 0, "I"),
        ("vermin_grading_scale", 1, "v0"),
        ("font_grading_scale", 4, "4_plus"),
        ("dankyu_grading_scale", 0, "7_kyuu"),
        ("split_status", 2, "climb_attempted"),
        ("sonar_packet_id", 1, "t1_pressure_depth"),
        ("sonar_heading", 0, "north"),
        ("sonar_message_type", 1, "canned_message"),
        ("sonar_message_source", 0, "dive_app"),
        ("dive_section_type", 1, "descent"),
        ("apnea_discipline", 0, "constant_weight_with_fins"),
    ];

    for (type_name, val, str_name) in new_type_checks {
        assert_eq!(enum_str_by_value(type_name, val), Some(str_name));
        assert_eq!(enum_value_by_str(type_name, str_name), Some(val));
        assert_eq!(base_type_for_type_name(type_name), Some(BaseType::Enum));
    }
}

#[test]
fn new_enum_values_on_existing_types() {
    assert_eq!(File::from_value(66), Some(File::TsbSonarEvents));
    assert_eq!(File::TsbDiverConfig.as_str(), "tsb_diver_config");
    assert_eq!(SubSport::from_str("station"), Some(SubSport::Station));
    assert_eq!(
        ActivityType::from_str("wheelchair_pushing"),
        Some(ActivityType::WheelchairPushing)
    );
    assert_eq!(
        WorkoutEquipment::from_str("lifting_blocks"),
        Some(WorkoutEquipment::LiftingBlocks)
    );
    assert_eq!(
        ExerciseCategory::from_str("custom"),
        Some(ExerciseCategory::Custom)
    );
    assert_eq!(ExerciseCategory::Custom as u16, 65533);
    assert_eq!(
        BenchPressExerciseName::from_str("bench_pin_press"),
        Some(BenchPressExerciseName::BenchPinPress)
    );

    // Selected new manufacturers & Garmin products from 21.200 -> 21.225
    assert_eq!(
        Manufacturer::from_str("cadence_app"),
        Some(Manufacturer::CadenceApp)
    );
    assert_eq!(Manufacturer::from_str("yakuru"), Some(Manufacturer::Yakuru));
    assert_eq!(GarminProduct::from_str("fr970"), Some(GarminProduct::Fr970));
    assert_eq!(
        GarminProduct::from_str("fr570_large"),
        Some(GarminProduct::Fr570Large)
    );
    assert_eq!(
        GarminProduct::from_str("fr570_small"),
        Some(GarminProduct::Fr570Small)
    );
    assert_eq!(
        GarminProduct::from_str("descent_x50i"),
        Some(GarminProduct::DescentX50i)
    );
    assert_eq!(
        GarminProduct::from_str("varia_rearvue820"),
        Some(GarminProduct::VariaRearvue820)
    );
    assert_eq!(
        GarminProduct::from_str("descent_x30"),
        Some(GarminProduct::DescentX30)
    );
    assert_eq!(
        GarminProduct::from_str("descent_x30i"),
        Some(GarminProduct::DescentX30i)
    );
}

#[test]
fn new_and_modified_message_fields_and_accumulate_flags() {
    // battery (104)
    let battery = mesg_info_by_num(104).unwrap();
    assert_eq!(battery.field(253).unwrap().name, "timestamp");
    let cap = battery.field(2).unwrap();
    assert_eq!(cap.name, "capacity");
    assert_eq!(cap.type_name, "uint8");
    assert_eq!(cap.units, Some("%"));

    // tsb_settings (365) arrays & types
    let tsb_settings = mesg_info_by_num(365).unwrap();
    assert_eq!(tsb_settings.field(0).unwrap().name, "tx_enable");
    assert_eq!(tsb_settings.field(8).unwrap().array, Some("[3]"));

    // tsb_diver_config (366)
    let tsb_diver = mesg_info_by_num(366).unwrap();
    assert_eq!(tsb_diver.field(1).unwrap().name, "diver_name");
    assert_eq!(tsb_diver.field(1).unwrap().array, Some("[N]"));
    assert_eq!(tsb_diver.field(2).unwrap().scale, Some(100.0));

    // session (18) new fields & temperature components
    let session = mesg_info_by_num(18).unwrap();
    assert_eq!(session.field(78).unwrap().name, "active_time");
    assert_eq!(session.field(159).unwrap().name, "enhanced_min_temperature");
    assert_eq!(session.field(160).unwrap().name, "enhanced_max_temperature");
    assert_eq!(session.field(161).unwrap().name, "enhanced_avg_temperature");
    assert_eq!(session.field(211).unwrap().name, "avg_grade_adjusted_speed");
    let s_avg_temp = session.field(57).unwrap();
    assert_eq!(s_avg_temp.components.len(), 1);
    assert_eq!(s_avg_temp.components[0].name, "enhanced_avg_temperature");
    assert_eq!(s_avg_temp.components[0].bits, 8);
    assert_eq!(s_avg_temp.components[0].units, Some("C"));

    // lap (19) new fields & temperature components
    let lap = mesg_info_by_num(19).unwrap();
    assert_eq!(lap.field(70).unwrap().name, "active_time");
    assert_eq!(lap.field(127).unwrap().name, "enhanced_min_temperature");
    assert_eq!(lap.field(128).unwrap().name, "enhanced_max_temperature");
    assert_eq!(lap.field(129).unwrap().name, "enhanced_avg_temperature");
    assert_eq!(lap.field(155).unwrap().name, "metabolic_calories");
    assert_eq!(lap.field(161).unwrap().name, "avg_grade_adjusted_speed");

    // record (20) enhanced_temperature + preserved d522e11 accumulate flags
    let record = mesg_info_by_num(20).unwrap();
    let rec_temp = record.field(13).unwrap();
    assert_eq!(rec_temp.components.len(), 1);
    assert_eq!(rec_temp.components[0].name, "enhanced_temperature");
    assert_eq!(rec_temp.components[0].bits, 8);
    assert_eq!(rec_temp.components[0].scale, None);
    assert_eq!(rec_temp.components[0].offset, None);
    assert_eq!(rec_temp.components[0].units, Some("C"));
    assert!(!rec_temp.components[0].accumulate);
    let rec_enh_temp = record.field(102).unwrap();
    assert_eq!(rec_enh_temp.name, "enhanced_temperature");
    assert_eq!(rec_enh_temp.type_name, "sint32");
    assert_eq!(rec_enh_temp.scale, Some(1000.0));
    assert_eq!(rec_enh_temp.units, Some("C"));
    // d522e11 regression guard: targets accumulate, containers do not
    assert!(record.field(5).unwrap().accumulate); // distance
    assert!(!record.field(8).unwrap().accumulate); // compressed_speed_distance
    assert!(!record.field(18).unwrap().accumulate); // cycles
    assert!(record.field(19).unwrap().accumulate); // total_cycles
    assert!(!record.field(28).unwrap().accumulate); // compressed_accumulated_power
    assert!(record.field(29).unwrap().accumulate); // accumulated_power
    let hr = mesg_info_by_num(132).unwrap();
    assert!(hr.field(9).unwrap().accumulate); // event_timestamp
    assert!(!hr.field(10).unwrap().accumulate); // event_timestamp_12

    // split (312) & split_summary (313)
    let split = mesg_info_by_num(312).unwrap();
    assert_eq!(split.field(69).unwrap().name, "climb_grading_scale");
    assert_eq!(split.field(70).unwrap().sub_fields.len(), 11);
    assert_eq!(split.field(71).unwrap().type_name, "split_status");
    assert_eq!(split.field(112).unwrap().type_name, "dive_section_type");
    assert_eq!(split.field(120).unwrap().type_name, "apnea_discipline");
    assert_eq!(split.field(171).unwrap().name, "enhanced_min_temperature");
    assert_eq!(split.field(172).unwrap().name, "enhanced_max_temperature");
    assert_eq!(split.field(173).unwrap().name, "enhanced_avg_temperature");

    let split_summary = mesg_info_by_num(313).unwrap();
    assert_eq!(split_summary.field(54).unwrap().name, "climb_grading_scale");
    assert_eq!(split_summary.field(55).unwrap().sub_fields.len(), 11);
    assert_eq!(
        split_summary.field(105).unwrap().name,
        "enhanced_min_temperature"
    );
    assert_eq!(
        split_summary.field(107).unwrap().name,
        "enhanced_avg_temperature"
    );

    // Other modified existing messages
    assert_eq!(
        mesg_info_by_num(30).unwrap().field(0).unwrap().type_name,
        "uint16"
    ); // weight_scale.weight
    assert_eq!(
        mesg_info_by_num(55).unwrap().field(41).unwrap().name,
        "pushes"
    ); // monitoring.pushes
    assert_eq!(
        mesg_info_by_num(101).unwrap().field(26).unwrap().name,
        "metabolic_calories"
    ); // length
    assert_eq!(
        mesg_info_by_num(142).unwrap().field(88).unwrap().name,
        "metabolic_calories"
    ); // segment_lap
    assert_eq!(
        mesg_info_by_num(209).unwrap().field(3).unwrap().name,
        "enhanced_altitude"
    ); // barometer_data
    assert_eq!(
        mesg_info_by_num(409).unwrap().field(1).unwrap().units,
        Some("C")
    ); // hsa_wrist_temperature_data.value
}

#[test]
fn record_temperature_expands_to_enhanced_temperature_and_encoder_writes_21225() {
    let record_msg = Message {
        global_mesg_num: MesgNum::Record as u16,
        name: "record",
        fields: vec![Field {
            name: "temperature".to_string(),
            kind: FieldKind::Standard { field_def_num: 13 },
            value: Value::SInt(25),
            units: Some("C".to_string()),
        }],
    };
    let battery_msg = Message {
        global_mesg_num: MesgNum::Battery as u16,
        name: "battery",
        fields: vec![Field {
            name: "capacity".to_string(),
            kind: FieldKind::Standard { field_def_num: 2 },
            value: Value::UInt(87),
            units: Some("%".to_string()),
        }],
    };
    let split_msg = Message {
        global_mesg_num: MesgNum::Split as u16,
        name: "split",
        fields: vec![
            Field {
                name: "climb_grading_scale".to_string(),
                kind: FieldKind::Standard { field_def_num: 69 },
                value: Value::Enum(Cow::Borrowed("yds")),
                units: None,
            },
            Field {
                name: "climb_grade_yds".to_string(),
                kind: FieldKind::Standard { field_def_num: 70 },
                value: Value::Enum(Cow::Borrowed("5_1")),
                units: None,
            },
            Field {
                name: "status".to_string(),
                kind: FieldKind::Standard { field_def_num: 71 },
                value: Value::Enum(Cow::Borrowed("climb_completed")),
                units: None,
            },
            Field {
                name: "avg_temperature".to_string(),
                kind: FieldKind::Standard { field_def_num: 32 },
                value: Value::SInt(18),
                units: Some("C".to_string()),
            },
        ],
    };

    let messages = vec![record_msg, battery_msg, split_msg];

    // Both Encoder::new() and Encoder::builder().build() must default to profile_version 21225
    for encoded in [
        Encoder::new().encode(&messages).unwrap(),
        Encoder::builder().build().encode(&messages).unwrap(),
    ] {
        fit::check_integrity(&encoded).unwrap();
        let header = FileHeader::parse(&encoded).unwrap();
        assert_eq!(header.profile_version, 21225);

        let (decoded, errors) = Decoder::builder(&encoded).build().read_all();
        assert!(errors.is_empty(), "unexpected decode errors: {errors:?}");
        assert_eq!(decoded.len(), 3);

        // Record: temperature -> enhanced_temperature expansion
        let rec = &decoded[0];
        assert_eq!(rec.name, "record");
        assert_eq!(rec.field("temperature").unwrap().value, Value::SInt(25));
        let enh = rec
            .field("enhanced_temperature")
            .expect("temperature should expand to enhanced_temperature");
        assert_eq!(enh.value.as_f64(), Some(25.0));
        assert_eq!(enh.units.as_deref(), Some("C"));

        // With apply_scale_and_offset(false), enhanced_temperature carries target raw (25 * 1000)
        let (unscaled, unscaled_errs) = Decoder::builder(&encoded)
            .apply_scale_and_offset(false)
            .build()
            .read_all();
        assert!(unscaled_errs.is_empty());
        assert_eq!(
            unscaled[0].field("enhanced_temperature").unwrap().value,
            Value::SInt(25_000)
        );

        // Battery: new message round-trip
        let bat = &decoded[1];
        assert_eq!(bat.name, "battery");
        assert_eq!(bat.field("capacity").unwrap().value, Value::UInt(87));

        // Split: climb grading subfield + split_status + avg_temperature expansion
        let spl = &decoded[2];
        assert_eq!(spl.name, "split");
        assert_eq!(
            spl.field("climb_grading_scale").unwrap().value,
            Value::Enum(Cow::Borrowed("yds"))
        );
        assert_eq!(
            spl.field("climb_grade_yds").unwrap().value,
            Value::Enum(Cow::Borrowed("5_1"))
        );
        assert_eq!(
            spl.field("status").unwrap().value,
            Value::Enum(Cow::Borrowed("climb_completed"))
        );
        let spl_enh_avg = spl
            .field("enhanced_avg_temperature")
            .expect("split.avg_temperature should expand to enhanced_avg_temperature");
        assert_eq!(spl_enh_avg.value.as_f64(), Some(18.0));
    }
}
