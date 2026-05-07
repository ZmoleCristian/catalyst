use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;
use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use stylance::import_crate_style;
use catalyst::views::builders::vendored::form::*;

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
    struct Profile {
        id: i64,
        name: String,
        age: i64,
        active: bool,
        password: String,
    }

    #[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
    struct Note {
        id: i64,
        title: String,
        body: String,
        created_at: String,
    }

    fn sample_profile() -> Profile {
        Profile {
            id: 7,
            name: String::from("Alice"),
            age: 30,
            active: true,
            password: String::from("hunter2"),
        }
    }

    fn json_obj(t: &Profile) -> Map<String, Value> {
        match serde_json::to_value(t) {
            Ok(Value::Object(m)) => m,
            _ => panic!("expected object"),
        }
    }

    #[test]
    fn plan_emits_all_visible_fields() {
        let initial = sample_profile();
        let obj = json_obj(&initial);
        let plan = build_plan(&obj, &BTreeMap::new());
        let names: Vec<&str> = plan.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"id"));
        assert!(names.contains(&"name"));
        assert!(names.contains(&"age"));
        assert!(names.contains(&"active"));
        assert!(!names.contains(&"password"), "password must be hidden by security default");
    }

    #[test]
    fn plan_uses_initial_values() {
        let initial = sample_profile();
        let obj = json_obj(&initial);
        let plan = build_plan(&obj, &BTreeMap::new());
        let name_entry = plan.iter().find(|e| e.name == "name").expect("name field");
        assert_eq!(name_entry.initial, Value::String(String::from("Alice")));
        let active_entry = plan.iter().find(|e| e.name == "active").expect("active field");
        assert_eq!(active_entry.initial, Value::Bool(true));
    }

    #[test]
    fn ignore_removes_field() {
        let initial = sample_profile();
        let obj = json_obj(&initial);
        let mut fields: BTreeMap<String, FieldMeta> = BTreeMap::new();
        fields.entry(String::from("age")).or_default().ignored = true;
        let plan = build_plan(&obj, &fields);
        let names: Vec<&str> = plan.iter().map(|e| e.name.as_str()).collect();
        assert!(!names.contains(&"age"));
    }

    #[test]
    fn label_override_replaces_default() {
        let initial = sample_profile();
        let obj = json_obj(&initial);
        let mut fields: BTreeMap<String, FieldMeta> = BTreeMap::new();
        fields.entry(String::from("name")).or_default().label = Some(String::from("Display Name"));
        let plan = build_plan(&obj, &fields);
        let entry = plan.iter().find(|e| e.name == "name").expect("name field");
        assert_eq!(entry.label, "Display Name");
    }

    #[test]
    fn input_kind_override_changes_type() {
        let initial = sample_profile();
        let obj = json_obj(&initial);
        let mut fields: BTreeMap<String, FieldMeta> = BTreeMap::new();
        fields.entry(String::from("name")).or_default().kind = Some(InputKind::TextArea);
        let plan = build_plan(&obj, &fields);
        let entry = plan.iter().find(|e| e.name == "name").expect("name field");
        assert!(matches!(entry.kind, InputKind::TextArea));
    }

    #[test]
    fn id_field_defaults_hidden() {
        let initial = sample_profile();
        let obj = json_obj(&initial);
        let plan = build_plan(&obj, &BTreeMap::new());
        let entry = plan.iter().find(|e| e.name == "id").expect("id field");
        assert!(matches!(entry.kind, InputKind::Hidden));
    }

    #[test]
    fn datetime_suffix_promotes_kind() {
        let initial = Note {
            id: 1,
            title: String::from("t"),
            body: String::from("b"),
            created_at: String::from("2026-04-01T10:30:00"),
        };
        let raw = match serde_json::to_value(&initial) {
            Ok(Value::Object(m)) => m,
            _ => panic!("expected object"),
        };
        let plan = build_plan(&raw, &BTreeMap::new());
        let entry = plan.iter().find(|e| e.name == "created_at").expect("created_at field");
        assert!(matches!(entry.kind, InputKind::DateTime));
    }

    #[test]
    fn fields_to_t_round_trips_typed_values() {
        let initial = sample_profile();
        let mut values: Map<String, Value> = Map::new();
        values.insert(String::from("id"), Value::Number(Number::from(7i64)));
        values.insert(String::from("name"), Value::String(String::from("Alice")));
        values.insert(String::from("age"), Value::Number(Number::from(30i64)));
        values.insert(String::from("active"), Value::Bool(true));
        values.insert(String::from("password"), Value::String(String::from("hunter2")));
        let parsed: Profile = fields_to_t(&values).expect("parse profile");
        assert_eq!(parsed, initial);
    }

    #[test]
    fn coerce_number_handles_int_and_float() {
        let int_orig = Value::Number(Number::from(0i64));
        let v = coerce_to_value("42", &InputKind::Number, &int_orig);
        assert_eq!(v, Value::Number(Number::from(42i64)));

        let float_orig = match Number::from_f64(0.5) {
            Some(n) => Value::Number(n),
            None => panic!("float make"),
        };
        let v = coerce_to_value("3.14", &InputKind::Number, &float_orig);
        match v {
            Value::Number(n) => assert!((n.as_f64().expect("f64") - 3.14).abs() < 1e-9),
            other => panic!("expected number, got {:?}", other),
        }
    }

    #[test]
    fn coerce_checkbox_handles_strings() {
        assert_eq!(coerce_to_value("true", &InputKind::Checkbox, &Value::Null), Value::Bool(true));
        assert_eq!(coerce_to_value("false", &InputKind::Checkbox, &Value::Null), Value::Bool(false));
        assert_eq!(coerce_to_value("", &InputKind::Checkbox, &Value::Null), Value::Bool(false));
        assert_eq!(coerce_to_value("on", &InputKind::Checkbox, &Value::Null), Value::Bool(true));
    }

    #[test]
    fn submit_round_trip_via_helper() {
        let mut values: Map<String, Value> = Map::new();
        values.insert(String::from("id"), coerce_to_value("11", &InputKind::Hidden, &Value::Number(Number::from(0i64))));
        values.insert(String::from("name"), coerce_to_value("Bob", &InputKind::Text, &Value::String(String::new())));
        values.insert(String::from("age"), coerce_to_value("99", &InputKind::Number, &Value::Number(Number::from(0i64))));
        values.insert(String::from("active"), coerce_to_value("false", &InputKind::Checkbox, &Value::Null));
        values.insert(String::from("password"), coerce_to_value("p", &InputKind::Password, &Value::Null));
        let parsed: Profile = fields_to_t(&values).expect("parse profile");
        assert_eq!(parsed.id, 11);
        assert_eq!(parsed.name, "Bob");
        assert_eq!(parsed.age, 99);
        assert!(!parsed.active);
        assert_eq!(parsed.password, "p");
    }
