use crate::codegen::schema_check::api_schema::*;
use derive_more::derive::Display;
use serde_json::{Map, Value};

// In schemars if an object references itself its named `#`
fn convert_reference_string(reference: String, initial_object_name: String) -> String {
    reference.trim_start_matches("#/$defs/").replace("#", &initial_object_name).to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub enum Exception {
    RemoveObjectFromChecking { object: String },
    RenameCheckingObject { api_object_name: String, rust_object_name: String },
    IgnoreFieldName { field_name: String },
    IgnoreObjectField { object: String, field_name: String },
    ExpandTelegramReference { reference: String },
    IgnoreFieldRequiredName { field_name: String },
    IgnoreFieldRequiredObjectName { object: String, field_name: String },
}

impl Exception {
    fn to_eval_rust(&self) -> String {
        match self {
            Self::RemoveObjectFromChecking { object } => {
                format!("Exception::RemoveObjectFromChecking {{ object: \"{object}\".to_owned() }}")
            }
            Self::RenameCheckingObject { api_object_name, rust_object_name } => {
                format!(
                    "Exception::RenameCheckingObject {{ api_object_name: \
                     \"{api_object_name}\".to_owned(), rust_object_name: \
                     \"{rust_object_name}\".to_owned() }}"
                )
            }
            Self::IgnoreFieldName { field_name } => {
                format!("Exception::IgnoreFieldName {{ field_name: \"{field_name}\".to_owned() }}")
            }
            Self::IgnoreObjectField { object, field_name } => format!(
                "Exception::IgnoreObjectField {{ object: \"{object}\".to_owned(), field_name: \
                 \"{field_name}\".to_owned() }}"
            ),
            Self::ExpandTelegramReference { reference } => {
                format!(
                    "Exception::ExpandTelegramReference {{ reference: \"{reference}\".to_owned() \
                     }}"
                )
            }
            Self::IgnoreFieldRequiredName { field_name } => format!(
                "Exception::IgnoreFieldRequiredName {{ field_name: \"{field_name}\".to_owned() }}"
            ),
            Self::IgnoreFieldRequiredObjectName { object, field_name } => format!(
                "Exception::IgnoreFieldRequiredObjectName {{ object: \"{object}\".to_owned(), \
                 field_name: \"{field_name}\".to_owned() }}"
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Exceptions {
    exceptions: Vec<Exception>,
}

impl Exceptions {
    pub fn new(exceptions: Vec<Exception>) -> Self {
        Self { exceptions }
    }

    fn extend(&mut self, exceptions: Vec<Exception>) {
        self.exceptions.extend(exceptions);
    }

    fn is_field_ignored(&self, field_name: String) -> bool {
        self.exceptions.contains(&Exception::IgnoreFieldName { field_name })
    }

    fn is_object_field_ignored(&self, object: String, field_name: String) -> bool {
        self.exceptions.contains(&Exception::IgnoreObjectField { object, field_name })
    }

    fn is_object_field_required_ignored(&self, object: String, field_name: String) -> bool {
        self.exceptions.contains(&Exception::IgnoreFieldRequiredObjectName { object, field_name })
    }

    fn is_field_required_ignored(&self, field_name: String) -> bool {
        self.exceptions.contains(&Exception::IgnoreFieldRequiredName { field_name })
    }

    fn is_expand_reference(&self, reference: String) -> bool {
        self.exceptions.contains(&Exception::ExpandTelegramReference { reference })
    }

    fn is_object_removed_from_checking(&self, object: String) -> bool {
        self.exceptions.contains(&Exception::RemoveObjectFromChecking { object })
    }

    fn get_renamed(&self, api_object: String) -> Option<String> {
        for exception in self.exceptions.iter() {
            if let Exception::RenameCheckingObject { api_object_name, rust_object_name } = exception
            {
                if *api_object_name == api_object {
                    return Some(rust_object_name.to_owned());
                }
            }
        }

        None
    }
}

#[derive(Debug, Display)]
pub enum ApiCheckError {
    #[display("Object `{object}` does not have `{field}` field")]
    FieldDoesNotExist { object: String, field: String },
    #[display("Object `{object}` has required `{field}` field, when it is not required")]
    FieldIsNotRequired { object: String, field: String },
    #[display("Object `{object}` has optional `{field}` field, when it is not optional")]
    FieldIsNotOptional { object: String, field: String },
    #[display(
        "`{field}` field of object `{object}` is of type `{raw_type}`, but the actual type is \
         `{actual_type}`"
    )]
    FieldReferenceTyDoesNotMatch {
        object: String,
        field: String,
        raw_type: String,
        actual_type: String,
    },
    #[display(
        "`{field}` field of object `{object}` is of type [{raw_type:?}], but the actual type is \
         [{actual_type:?}]"
    )]
    FieldTyDoesNotMatch { object: String, field: String, raw_type: Kind, actual_type: Kind },
    #[display("`{field}` field of `{object}` needs a 64-bit integer")]
    IntegerTooNarrow { object: String, field: String },
    #[display("`{object}` has no Rust representation for API alternative {kind:?}")]
    MissingUnionAlternative { object: String, kind: Kind },
    #[display(
        "`{field}` field of object `{object}` has enum {raw_enum:?}, but the actual enum is \
         {actual_enum:?}"
    )]
    EnumsDoNotMatch {
        object: String,
        field: String,
        raw_enum: Vec<String>,
        actual_enum: Vec<String>,
    },
}

// Helper enum for parsing
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    String,
    Integer,
    Boolean,
    Number,
    Array,
    Object,
    Null,
    Reference { reference: String },
    Unknown,
}

// Returns if the value is required and its type
fn get_type(prop: &Value, initial_object_name: String) -> (bool, Kind) {
    let mut required = true;
    let mut prop_type: Option<Type> = None;
    let mut item_kind: Option<Kind> = None; // Used for arrays
    let mut string_enumeration: Vec<String> = vec![];

    // `anyOf` is usually either a Recipient, an optional field, or a union.
    if let Some(any_of) = prop.get("anyOf") {
        if let Some(array) = any_of.as_array() {
            let mut types_array = vec![];
            let mut contains_null = false;
            for variant in array {
                let (variant_required, variant_type) =
                    get_type(variant, initial_object_name.clone());
                if !variant_required {
                    required = false;
                }
                if matches!(variant_type, Kind::Null) {
                    contains_null = true;
                    required = false;
                } else {
                    types_array.push(variant_type);
                }
            }

            // This is most likely Recipient with string/int type
            if types_array.len() == 2
                && types_array.contains(&Kind::Reference { reference: "ChatId".to_owned() })
                && types_array.iter().any(|x| {
                    matches!(x, Kind::String { default: _, min_len: _, max_len: _, enumeration: _ })
                })
            {
                // Further checking is pointless, we already know its Recipient
                return (
                    required,
                    Kind::AnyOf {
                        any_of: vec![
                            KindWrapper(Kind::Integer {
                                default: None,
                                min: None,
                                max: None,
                                enumeration: vec![],
                            }),
                            KindWrapper(Kind::String {
                                default: None,
                                min_len: None,
                                max_len: None,
                                enumeration: vec![],
                            }),
                        ],
                    },
                );
            }

            return match types_array.len() {
                0 if contains_null => (required, Kind::Null),
                0 => (required, Kind::AnyOf { any_of: vec![] }),
                1 => (required, types_array.pop().unwrap()),
                _ => (
                    required,
                    Kind::AnyOf { any_of: types_array.into_iter().map(KindWrapper).collect() },
                ),
            };
        }
    } else if let Some(r) = prop.get("$ref") {
        if let Some(s) = r.as_str() {
            required = true;
            prop_type = Some(Type::Reference {
                reference: convert_reference_string(s.to_owned(), initial_object_name.clone()),
            });
        }
    } else if let Some(ty) = prop.get("type") {
        if ty.is_array() {
            let arr = ty.as_array().unwrap();

            for t in arr {
                if t == "null" {
                    required = false;
                } else {
                    prop_type = Some(parse_type(t));
                }
            }
        } else {
            required = true;
            prop_type = Some(parse_type(ty));
        }
    } else if let Some(one_of) = prop.get("oneOf") {
        // If its oneOf, its probably an enum, probably of String
        if let Some(array) = one_of.as_array() {
            // Just extract the type while checking, if all elements are of the same type
            let mut all_variant_type = None;
            for variant in array {
                let variant_type = get_type(variant, initial_object_name.clone()).1;

                if all_variant_type.is_none() {
                    all_variant_type = Some(variant_type.clone())
                } else if std::mem::discriminant(&all_variant_type.clone().unwrap())
                    != std::mem::discriminant(&variant_type)
                {
                    panic!(
                        "Object `{initial_object_name}`: oneOf variant has a different type. \
                         Initial type: {all_variant_type:?}, got type: {variant_type:?}"
                    );
                }

                // Saves all string enum variants to check later
                if let Kind::String { default: _, min_len: _, max_len: _, enumeration } =
                    variant_type
                {
                    string_enumeration.extend(enumeration);
                }
            }

            if all_variant_type.is_none() {
                panic!("Object `{initial_object_name}`: oneOf variants has no type");
            }

            if let Some(Kind::String { default: _, min_len: _, max_len: _, enumeration }) =
                &mut all_variant_type
            {
                *enumeration = string_enumeration
            }

            return (required, all_variant_type.unwrap());
        }
    } else {
        panic!("Object `{initial_object_name}`: No type source was found, {prop:?}")
    }

    if prop_type == Some(Type::Array) {
        if let Some(item) = prop.get("items") {
            item_kind = Some(get_type(item, initial_object_name.clone()).1);
        } else {
            panic!("Object `{initial_object_name}`: Array without items!");
        }
    } else if prop_type == Some(Type::String) {
        if let Some(enumeration) = prop.get("enum").and_then(|x| x.as_array()) {
            string_enumeration.extend(
                enumeration
                    .iter()
                    .map(|x| x.as_str().expect("enum variant is not a string").to_owned())
                    .collect::<Vec<String>>(),
            );
        } else if let Some(one_variant) = prop.get("const").and_then(|x| x.as_str()) {
            string_enumeration.push(one_variant.to_owned());
        }
    }

    let prop_kind = match (prop_type, item_kind) {
        (Some(Type::Integer), None) => {
            let min = prop.get("minimum").and_then(Value::as_i64).or_else(|| {
                match prop.get("format").and_then(Value::as_str) {
                    Some("int8") => Some(i8::MIN.into()),
                    Some("int16") => Some(i16::MIN.into()),
                    Some("int32") => Some(i32::MIN.into()),
                    Some("int64") => Some(i64::MIN),
                    _ => None,
                }
            });
            let max = prop.get("maximum").and_then(Value::as_i64).or_else(|| {
                match prop.get("format").and_then(Value::as_str) {
                    Some("int8") => Some(i8::MAX.into()),
                    Some("uint8") => Some(u8::MAX.into()),
                    Some("int16") => Some(i16::MAX.into()),
                    Some("uint16") => Some(u16::MAX.into()),
                    Some("int32") => Some(i32::MAX.into()),
                    Some("uint32") => Some(u32::MAX.into()),
                    Some("int64" | "uint64") => Some(i64::MAX),
                    _ => None,
                }
            });
            Kind::Integer { default: None, min, max, enumeration: vec![] }
        }
        (Some(Type::String), None) => Kind::String {
            default: None,
            min_len: None,
            max_len: None,
            enumeration: string_enumeration,
        },
        (Some(Type::Number), None) => Kind::Float,
        (Some(Type::Null), None) => Kind::Null,
        (Some(Type::Boolean), None) => Kind::Bool { default: None },
        (Some(Type::Reference { reference }), None) => Kind::Reference { reference },
        (Some(Type::Array), Some(array_type)) => {
            Kind::Array { array: Box::new(KindWrapper(array_type)) }
        }
        (prop_type, item_kind) => unreachable!(
            "Object `{initial_object_name}`: Any other doesn't make sense. Prop type: \
             {prop_type:?}; Item kind: {item_kind:?}"
        ),
    };

    (required, prop_kind)
}

fn kinds_compatible(rust_kind: &Kind, api_kind: &Kind) -> bool {
    match (rust_kind, api_kind) {
        (Kind::AnyOf { any_of: rust }, Kind::AnyOf { any_of: api }) => any_of_compatible(rust, api),
        (Kind::Reference { reference: rust }, Kind::Reference { reference: api }) => rust == api,
        (Kind::Array { array: rust }, Kind::Array { array: api }) => {
            kinds_compatible(&rust.0, &api.0)
        }
        (Kind::String { enumeration: rust, .. }, Kind::String { enumeration: api, .. })
            if !rust.is_empty() && !api.is_empty() =>
        {
            let mut rust = rust.clone();
            let mut api = api.clone();
            rust.sort();
            api.sort();
            rust == api
        }
        _ => std::mem::discriminant(rust_kind) == std::mem::discriminant(api_kind),
    }
}

fn any_of_compatible(rust: &[KindWrapper], api: &[KindWrapper]) -> bool {
    if rust.len() != api.len() {
        return false;
    }

    fn matches_from(
        rust: &[KindWrapper],
        api: &[KindWrapper],
        index: usize,
        used: &mut [bool],
    ) -> bool {
        if index == rust.len() {
            return true;
        }

        for (api_index, api_kind) in api.iter().enumerate() {
            if !used[api_index] && kinds_compatible(&rust[index].0, &api_kind.0) {
                used[api_index] = true;
                if matches_from(rust, api, index + 1, used) {
                    return true;
                }
                used[api_index] = false;
            }
        }

        false
    }

    matches_from(rust, api, 0, &mut vec![false; api.len()])
}

fn parse_type(val: &Value) -> Type {
    match val.as_str() {
        Some("string") => Type::String,
        Some("integer") => Type::Integer,
        Some("boolean") => Type::Boolean,
        Some("number") => Type::Number,
        Some("array") => Type::Array,
        Some("object") => Type::Object,
        Some("null") => Type::Null,
        _ => Type::Unknown,
    }
}

// Converts an array of references (usually from oneOf or anyOf) and returns an
// array of fields, including duplicates
fn extract_fields_from_references_array(
    array: Vec<Value>,
    official_types: Vec<String>,
    references: &Value,
    initial_object_name: String,
    most_fields_are_optional: bool,
    all_fields_are_optional: bool, // The difference between them is that if code detects that some
    // field exists in all references, all_fields_are_optional will still make them optional
    exceptions: &Exceptions,
) -> Vec<Property> {
    let mut fields = vec![];

    // Gets all of the fields in one big array
    for value in array.clone() {
        if value.get("type").map(Value::as_str) == Some("object".into()) {
            let x = get_fields_of_rust_object(
                &value,
                official_types.clone(),
                references,
                initial_object_name.clone(),
                false, // If `most_fields_are_optional` is true, the fields will be made optional
                // later
                exceptions,
            );
            fields.extend(x);
            continue;
        }

        // schemars >= 1.1 represents a flattened `Option<Enum>` as
        // `anyOf: [{ oneOf: [...] }, {}]`: recurse into the nested union and
        // skip the empty "anything" schema.
        if value.get("oneOf").is_some() || value.get("anyOf").is_some() {
            fields.extend(get_fields_of_rust_object(
                &value,
                official_types.clone(),
                references,
                initial_object_name.clone(),
                false,
                exceptions,
            ));
            continue;
        }
        if value.as_object().is_some_and(|o| o.is_empty()) {
            continue;
        }

        let (required, field_type) = get_type(&value, initial_object_name.clone());

        if let Kind::Reference { reference } = field_type {
            let reference_object = references.get(reference).unwrap();

            fields.extend(get_fields_of_rust_object(
                reference_object,
                official_types.clone(),
                references,
                initial_object_name.clone(),
                !required,
                exceptions,
            ));
        } else {
            continue; // Its probably an empty field like
                      // ButtonRequest::Location
        }
    }

    let fields_clone = fields.clone();

    // If some field appears as much times are there are references, its in every
    // single reference, and is required. Otherwise - make it optional.
    for field in fields.iter_mut() {
        let fields_count = fields_clone
            .iter()
            .filter(|x| {
                // The fields have to be required in the first place to retain it
                x.name == field.name
                    && (x.kind == field.kind
                        || matches!(
                            (&x.kind.0, &field.kind.0),
                            (Kind::String { .. }, Kind::String { .. })
                        ) && x.name == "type")
                    && field.required
                    && x.required
            })
            .count();
        if fields_count == array.len() {
            if all_fields_are_optional {
                field.required = false;
            } // Otherwise - do nothing, the field is required
        } else if most_fields_are_optional || all_fields_are_optional {
            field.required = false
        }
    }

    fields
}

// If the reference is a wrapper, like `PollId`, it will expand it to String or
// Integer
fn expand_reference(
    references: &Value,
    reference: String,
    field_name: String,
    initial_object_name: String,
) -> Option<Kind> {
    let reference_object = references
        .get(&reference)
        .unwrap_or_else(|| panic!("Reference does not exist, {field_name}, {reference}"));

    // A check if its really a wrapper and not smth like FileMeta
    if reference_object.get("type").and_then(|x| x.as_str()) != Some("object") {
        let (reference_required, reference_kind) =
            get_type(reference_object, initial_object_name.clone());

        assert!(
            reference_required,
            "Required assertion is false: {initial_object_name}, field: {field_name}"
        );

        return Some(reference_kind);
    }

    None
}

// Gets an array of properties and returns their parsed values
fn extract_fields_from_properties_object(
    rust_object: &Map<String, Value>,
    official_types: Vec<String>,
    references: &Value,
    initial_object_name: String,
    all_fields_are_optional: bool,
    exceptions: &Exceptions,
) -> Vec<Property> {
    let mut fields = vec![];

    for (name, prop) in rust_object {
        let (required, mut kind) = get_type(prop, initial_object_name.clone());

        // Here we flatten the types like ChatId and others
        if let Kind::Reference { ref reference } = kind {
            // If its a reference that isnt in official types, its probably a wrapper for a
            // type
            if !official_types.contains(reference)
                // Some official types are still in need of being expanded, like InputFile
                || exceptions.is_expand_reference(reference.to_owned())
            {
                if let Some(reference_kind) = expand_reference(
                    references,
                    reference.to_owned(),
                    name.to_owned(),
                    initial_object_name.clone(),
                ) {
                    kind = reference_kind
                }
            }
        } else if let Kind::Array { ref array } = kind {
            if let Kind::Reference { ref reference } = array.0 {
                if !official_types.contains(reference)
                    || exceptions.is_expand_reference(reference.to_owned())
                {
                    if let Some(reference_kind) = expand_reference(
                        references,
                        reference.to_owned(),
                        name.to_owned(),
                        initial_object_name.clone(),
                    ) {
                        kind = Kind::Array { array: Box::new(KindWrapper(reference_kind)) }
                    }
                }
            }
        }
        fields.push(Property {
            name: name.to_owned(),
            description: prop
                .get("description")
                .unwrap_or(&Value::String(String::new()))
                .as_str()
                .unwrap_or("")
                .to_owned(),
            required: required && !all_fields_are_optional,
            kind: KindWrapper(kind),
        });
    }

    fields
}

// Adds new fields while removing duplicates
fn extend_fields(fields: &mut Vec<Property>, new_fields: Vec<Property>) {
    for field in new_fields {
        if let Some(existing) = fields.iter_mut().find(|x| x.name == field.name) {
            if let (
                Kind::String { enumeration: left, .. },
                Kind::String { enumeration: right, .. },
            ) = (&mut existing.kind.0, field.kind.0)
            {
                if left.is_empty() || right.is_empty() {
                    left.clear(); // An unconstrained alternative accepts any
                                  // string.
                } else {
                    left.extend(right);
                    left.sort_unstable();
                    left.dedup();
                }
            }
        } else {
            fields.push(field);
        }
    }
}

fn get_fields_of_rust_object(
    rust_object: &Value,
    official_types: Vec<String>,
    references: &Value,
    initial_object_name: String,
    all_fields_are_optional: bool,
    exceptions: &Exceptions,
) -> Vec<Property> {
    let mut fields = vec![];
    let empty_array = Value::Array(vec![]);
    let empty_obj = Value::Null;

    if let Some(props) = rust_object.get("properties").unwrap_or(&empty_obj).as_object() {
        extend_fields(
            &mut fields,
            extract_fields_from_properties_object(
                props,
                official_types.clone(),
                references,
                initial_object_name.clone(),
                all_fields_are_optional,
                exceptions,
            ),
        );
    }

    if let Some(one_of) = rust_object.get("oneOf").unwrap_or(&empty_array).as_array() {
        extend_fields(
            &mut fields,
            extract_fields_from_references_array(
                one_of.to_vec(),
                official_types.clone(),
                references,
                initial_object_name.clone(),
                true,
                all_fields_are_optional,
                exceptions,
            ),
        );
    }

    if let Some(any_of) = rust_object.get("anyOf").unwrap_or(&empty_array).as_array() {
        extend_fields(
            &mut fields,
            extract_fields_from_references_array(
                any_of.to_vec(),
                official_types.clone(),
                references,
                initial_object_name.clone(),
                true,
                all_fields_are_optional,
                exceptions,
            ),
        );
    }

    if let Some(ref_string) = rust_object.get("$ref").unwrap_or(&empty_obj).as_str() {
        let reference_object = references
            .get(convert_reference_string(ref_string.to_owned(), initial_object_name.clone()))
            .unwrap();
        extend_fields(
            &mut fields,
            get_fields_of_rust_object(
                reference_object,
                official_types.clone(),
                references,
                initial_object_name.clone(),
                all_fields_are_optional,
                exceptions,
            ),
        );
    }

    fields
}

fn check_struct_kind(
    rust_kind: &Kind,
    api_kind: &Kind,
    field_name: String,
    object_name: String,
    errors: &mut Vec<ApiCheckError>,
) {
    if let (Kind::AnyOf { any_of: rust }, Kind::AnyOf { any_of: api }) = (rust_kind, api_kind) {
        if !any_of_compatible(rust, api) {
            errors.push(ApiCheckError::FieldTyDoesNotMatch {
                object: object_name,
                field: field_name,
                raw_type: rust_kind.clone(),
                actual_type: api_kind.clone(),
            });
        }
    // Basic check so that if one field is Bool, but is supposed to be an
    // Integer it is caught
    } else if std::mem::discriminant(rust_kind) != std::mem::discriminant(api_kind) {
        errors.push(ApiCheckError::FieldTyDoesNotMatch {
            object: object_name,
            field: field_name,
            raw_type: rust_kind.clone(),
            actual_type: api_kind.clone(),
        });
    } else if let (
        Kind::Reference { reference: rust_reference },
        Kind::Reference { reference: api_reference },
    ) = (rust_kind, api_kind)
    {
        if rust_reference != api_reference {
            errors.push(ApiCheckError::FieldReferenceTyDoesNotMatch {
                object: object_name,
                field: field_name,
                raw_type: rust_reference.to_owned(),
                actual_type: api_reference.to_owned(),
            });
        }
    } else if let (Kind::Array { array: rust_array }, Kind::Array { array: api_array }) =
        (rust_kind, api_kind)
    {
        check_struct_kind(&rust_array.0, &api_array.0, field_name, object_name, errors);
    } else if let (
        Kind::String { default: _, min_len: _, max_len: _, enumeration: mut rust_enum },
        Kind::String { default: _, min_len: _, max_len: _, enumeration: mut api_enum },
    ) = (rust_kind.clone(), api_kind.clone())
    {
        // We check only if the existing enums are all good, if any one of these is
        // empty then there's nothing to check
        if !api_enum.is_empty() && !rust_enum.is_empty() {
            rust_enum.sort();
            api_enum.sort();
            if rust_enum != api_enum {
                errors.push(ApiCheckError::EnumsDoNotMatch {
                    object: object_name,
                    field: field_name,
                    raw_enum: rust_enum.to_vec(),
                    actual_enum: api_enum.to_vec(),
                });
            }
        }
    }
}

fn check_struct_field(
    rust_field: &Property,
    api_field: &Property,
    field_name: String,
    object_name: String,
    errors: &mut Vec<ApiCheckError>,
    exceptions: &Exceptions,
) {
    if exceptions.is_field_ignored(field_name.clone())
        || exceptions.is_object_field_ignored(object_name.clone(), field_name.clone())
    {
        return;
    }

    let rust_kind = rust_field.kind.0.clone();
    let api_kind = api_field.kind.0.clone();

    check_struct_kind(&rust_kind, &api_kind, field_name.clone(), object_name.clone(), errors);
    if let Kind::Integer { max, .. } = rust_kind {
        let description = api_field.description.to_ascii_lowercase();
        let wide = ["52 significant bits", "52 bits", "52-bit", "64-bit integer"]
            .into_iter()
            .any(|phrase| description.contains(phrase))
            || matches!(api_kind, Kind::Integer { max: Some(max), .. } if max > i64::from(u32::MAX))
            || matches!(api_kind, Kind::Integer { min: Some(min), .. } if min < i64::from(i32::MIN));
        if wide && max.is_none_or(|max| max <= i64::from(u32::MAX)) {
            errors.push(ApiCheckError::IntegerTooNarrow {
                object: object_name.clone(),
                field: field_name.clone(),
            });
        }
    }

    if exceptions.is_field_required_ignored(field_name.clone())
        || exceptions.is_object_field_required_ignored(object_name.clone(), field_name.clone())
    {
        return;
    }

    // We have a lot skip_serializing_if for bools
    if !matches!(rust_kind, Kind::Bool { default: _ }) {
        if rust_field.required && !api_field.required {
            errors
                .push(ApiCheckError::FieldIsNotRequired { object: object_name, field: field_name });
        } else if !rust_field.required && api_field.required {
            errors
                .push(ApiCheckError::FieldIsNotOptional { object: object_name, field: field_name });
        }
    }
}

// Gets all the fields out of the check schema object
fn get_fields_of_api_object(api_schema: &ApiSchema, api_object: &Object) -> Vec<Property> {
    let mut fields = vec![];

    match api_object.data.clone() {
        ObjectData::Properties { properties } => fields.extend(properties),
        ObjectData::AnyOf { any_of } => {
            let mut reference_fields_arrays = vec![];

            // First, we convert an array of references into an array of their fields
            for value in any_of {
                if let Kind::Reference { reference } = value.0 {
                    let reference_object =
                        api_schema.objects.iter().find(|x| x.name == reference).unwrap();
                    let mut reference_fields =
                        get_fields_of_api_object(api_schema, reference_object);
                    for field in &mut reference_fields {
                        if field.name == "type" {
                            if let Kind::String { default: Some(tag), enumeration, .. } =
                                &mut field.kind.0
                            {
                                if enumeration.is_empty() {
                                    enumeration.push(tag.clone());
                                }
                            }
                        }
                    }
                    reference_fields_arrays.push(reference_fields);
                } else {
                    // Primitive alternatives (for example plain or list RichText)
                    // do not contribute object fields.
                    reference_fields_arrays.push(vec![]);
                }
            }

            let reference_fields_arrays_clone = reference_fields_arrays.clone();

            // Second, we check them and add them to `fields`
            for reference_fields_array in reference_fields_arrays.iter_mut() {
                for reference_field in reference_fields_array.iter_mut() {
                    // This basically checks if all references have the same field. If yes, it is
                    // required. If not - set the required to false
                    if !(reference_fields_arrays_clone.iter().all(|x| {
                        x.iter().any(|y| {
                            y.name == reference_field.name
                                && (y.kind == reference_field.kind
                                    || matches!(
                                        (&y.kind.0, &reference_field.kind.0),
                                        (Kind::String { .. }, Kind::String { .. })
                                    ) && y.name == "type")
                                && y.required
                        })
                    })) {
                        reference_field.required = false;
                    }
                }
                extend_fields(&mut fields, reference_fields_array.to_vec());
            }
        }
        ObjectData::Unknown => {
            // Its an empty object
            fields = vec![];
        }
    }

    fields
}

pub fn check_object(
    api_schema: ApiSchema,
    rust_object: schemars::Schema,
    api_object_name: String,
    errors: &mut Vec<ApiCheckError>,
    exceptions: &Exceptions,
) {
    let official_types: Vec<String> = api_schema.objects.iter().map(|x| x.name.clone()).collect();
    let initial_object_name = rust_object.get("title").unwrap().as_str().unwrap().to_owned();

    let api_object = api_schema.objects.iter().find(|x| x.name == api_object_name).unwrap();

    let empty_object = Value::Object(serde_json::Map::new());
    let references = rust_object.get("$defs").unwrap_or(&empty_object);

    let mut rust_fields = get_fields_of_rust_object(
        rust_object.as_value(),
        official_types,
        references,
        initial_object_name.clone(),
        false,
        exceptions,
    );

    // VoiceNote is supported by this crate's input adapters, but Telegram does
    // not list it in the InputMedia union. Check all other discriminators.
    if api_object_name == "InputMedia" {
        if let Some(Kind::String { enumeration, .. }) =
            rust_fields.iter_mut().find(|field| field.name == "type").map(|field| &mut field.kind.0)
        {
            enumeration.retain(|tag| tag != "voice_note");
        }
    }

    if let ObjectData::AnyOf { any_of } = &api_object.data {
        let mut rust_alternatives = Vec::new();
        for alternative in rust_object
            .get("anyOf")
            .or_else(|| rust_object.get("oneOf"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if !matches!(alternative.get("type").and_then(Value::as_str), Some("object"))
                && alternative.get("type").is_some()
            {
                rust_alternatives.push(get_type(alternative, initial_object_name.clone()).1);
            }
        }
        for KindWrapper(kind) in any_of {
            if !matches!(kind, Kind::Reference { .. })
                && !rust_alternatives.iter().any(|rust| kinds_compatible(rust, kind))
            {
                errors.push(ApiCheckError::MissingUnionAlternative {
                    object: initial_object_name.clone(),
                    kind: kind.clone(),
                });
            }
        }
    }
    let api_fields = get_fields_of_api_object(&api_schema, api_object);

    for api_field in api_fields {
        if let Some(rust_field) = rust_fields.iter().find(|x| x.name == api_field.name) {
            check_struct_field(
                rust_field,
                &api_field,
                api_field.name.clone(),
                initial_object_name.clone(),
                errors,
                exceptions,
            );
        } else if !exceptions.is_field_ignored(api_field.name.clone())
            && !exceptions
                .is_object_field_ignored(initial_object_name.clone(), api_field.name.clone())
        {
            errors.push(ApiCheckError::FieldDoesNotExist {
                object: initial_object_name.clone(),
                field: api_field.name.clone(),
            });
        }
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use crate::codegen::{ensure_file_contents, project_root, reformat};
    use schemars::schema_for;

    #[derive(schemars::JsonSchema)]
    struct TestAnimation {
        id: String,
    }

    #[derive(schemars::JsonSchema)]
    struct TestAudio {
        id: String,
    }

    #[derive(schemars::JsonSchema)]
    struct TestPhoto {
        id: String,
    }

    #[derive(schemars::JsonSchema)]
    struct TestVideo {
        id: String,
    }

    #[derive(schemars::JsonSchema)]
    struct TestVoiceNote {
        id: String,
    }

    #[derive(schemars::JsonSchema)]
    #[schemars(inline, untagged)]
    enum ReversedMedia {
        VoiceNote(TestVoiceNote),
        Video(TestVideo),
        Photo(TestPhoto),
        Audio(TestAudio),
        Animation(TestAnimation),
    }

    #[derive(schemars::JsonSchema)]
    struct AnyOfHolder {
        media: ReversedMedia,
    }

    #[derive(schemars::JsonSchema)]
    #[schemars(inline, untagged)]
    enum MissingMedia {
        VoiceNote(TestVoiceNote),
        Video(TestVideo),
        Photo(TestPhoto),
        Audio(TestAudio),
    }

    #[derive(schemars::JsonSchema)]
    struct MissingAnyOfHolder {
        media: MissingMedia,
    }

    fn any_of_schema() -> ApiSchema {
        ApiSchema {
            version: Version { major: 0, minor: 0, patch: 0 },
            recent_changes: Date { year: 1970, month: 1, day: 1 },
            methods: vec![],
            objects: vec![Object {
                name: "AnyOfHolder".to_owned(),
                description: String::new(),
                data: ObjectData::Properties {
                    properties: vec![Property {
                        name: "media".to_owned(),
                        description: String::new(),
                        required: true,
                        kind: KindWrapper(Kind::AnyOf {
                            any_of: [
                                "TestAnimation",
                                "TestAudio",
                                "TestPhoto",
                                "TestVideo",
                                "TestVoiceNote",
                            ]
                            .into_iter()
                            .map(|reference| {
                                KindWrapper(Kind::Reference { reference: reference.to_owned() })
                            })
                            .collect(),
                        }),
                    }],
                },
                documentation_link: String::new(),
            }],
        }
    }

    #[test]
    fn any_of_members_are_order_independent_and_complete() {
        let exceptions = Exceptions::new(vec![]);

        let mut errors = vec![];
        check_object(
            any_of_schema(),
            schema_for!(AnyOfHolder),
            "AnyOfHolder".to_owned(),
            &mut errors,
            &exceptions,
        );
        assert!(errors.is_empty(), "{errors:?}");

        let mut errors = vec![];
        check_object(
            any_of_schema(),
            schema_for!(MissingAnyOfHolder),
            "AnyOfHolder".to_owned(),
            &mut errors,
            &exceptions,
        );
        assert!(matches!(errors.as_slice(), [ApiCheckError::FieldTyDoesNotMatch { .. }]));
    }

    #[test]
    fn detects_narrow_wrapper_and_checks_wide_topic_id() {
        #[derive(schemars::JsonSchema)]
        struct NarrowId(i32);
        #[derive(schemars::JsonSchema)]
        struct NarrowTopic {
            topic_id: NarrowId,
            user: Option<crate::types::User>,
        }

        let mut errors = vec![];
        let exceptions = Exceptions::new(vec![]);
        check_object(
            get_api_schema(),
            schema_for!(NarrowTopic),
            "DirectMessagesTopic".into(),
            &mut errors,
            &exceptions,
        );
        assert!(matches!(errors.as_slice(), [ApiCheckError::IntegerTooNarrow { .. }]));
        errors.clear();
        check_object(
            get_api_schema(),
            schema_for!(crate::types::DirectMessagesTopic),
            "DirectMessagesTopic".into(),
            &mut errors,
            &exceptions,
        );
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn checks_string_and_recursive_array_rich_text_alternatives() {
        let mut api = get_api_schema();
        let object = api.objects.iter_mut().find(|object| object.name == "RichText").unwrap();
        let ObjectData::AnyOf { any_of } = &mut object.data else {
            panic!("RichText is not a union")
        };
        let extra: Vec<KindWrapper> = serde_json::from_value(serde_json::json!([
            {"type":"string","enumeration":[]},
            {"type":"array","array":{"type":"reference","reference":"RichText"}}
        ]))
        .unwrap();
        for kind in extra {
            if !any_of.contains(&kind) {
                any_of.push(kind);
            }
        }

        let exceptions = Exceptions::new(vec![]);
        let mut errors = vec![];
        check_object(
            api.clone(),
            schema_for!(crate::types::RichText),
            "RichText".into(),
            &mut errors,
            &exceptions,
        );
        assert!(errors.is_empty(), "{errors:?}");
        check_object(
            api,
            schema_for!(crate::types::RichTextKind),
            "RichText".into(),
            &mut errors,
            &exceptions,
        );
        assert_eq!(
            errors
                .iter()
                .filter(|error| matches!(error, ApiCheckError::MissingUnionAlternative { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn codegen_types_checking() {
        let generator = "codegen_schema_types_check";
        let codegen_path =
            project_root().join("src/codegen/schema_check/rust_types_check_tests.rs");

        // These are exceptions that apply to the types and objects
        // Fields that are usually problematic are better to skip completely
        let mut exceptions = Exceptions::new(vec![
            Exception::IgnoreFieldName { field_name: "transaction_type".to_owned() },
            Exception::IgnoreFieldName { field_name: "sticker_type".to_owned() },
            Exception::IgnoreFieldName { field_name: "source".to_owned() },
        ]);

        // Fields that usually have something different with Option<>
        exceptions.extend(vec![
            // Passport reuses FileMeta, which tolerates omitted file sizes.
            Exception::IgnoreFieldRequiredObjectName {
                object: "PassportFile".to_owned(),
                field_name: "file_size".to_owned(),
            },
            // They have a default
            Exception::IgnoreFieldRequiredObjectName {
                object: "PreCheckoutQuery".to_owned(),
                field_name: "order_info".to_owned(),
            },
            Exception::IgnoreFieldRequiredObjectName {
                object: "SuccessfulPayment".to_owned(),
                field_name: "order_info".to_owned(),
            },
            Exception::IgnoreFieldRequiredObjectName {
                object: "KeyboardButtonRequestUsers".to_owned(),
                field_name: "max_quantity".to_owned(),
            },
            Exception::IgnoreFieldRequiredObjectName {
                object: "KeyboardMarkup".to_owned(),
                field_name: "input_field_placeholder".to_owned(),
            },
            Exception::IgnoreFieldRequiredObjectName {
                object: "TextQuote".to_owned(),
                field_name: "entities".to_owned(),
            },
            Exception::IgnoreFieldRequiredObjectName {
                object: "InputSticker".to_owned(),
                field_name: "keywords".to_owned(),
            },
            Exception::IgnoreFieldRequiredObjectName {
                object: "File".to_owned(),
                field_name: "file_path".to_owned(),
            },
        ]);

        // Some fields in objects need to be ignored
        exceptions.extend(vec![
            // Its a tag
            Exception::IgnoreObjectField {
                object: "ChatMember".to_owned(),
                field_name: "status".to_owned(),
            },
        ]);

        // Some TBA types exist, but don't actually do anything
        exceptions
            .extend(vec![Exception::ExpandTelegramReference { reference: "InputFile".to_owned() }]);

        // These are exceptions that apply to codegen
        let mut objects_exceptions = Exceptions::new(vec![
            // They are in a single struct
            Exception::RemoveObjectFromChecking { object: "MessageOriginUser".to_owned() },
            Exception::RemoveObjectFromChecking { object: "MessageOriginHiddenUser".to_owned() },
            Exception::RemoveObjectFromChecking { object: "MessageOriginChat".to_owned() },
            Exception::RemoveObjectFromChecking { object: "MessageOriginChannel".to_owned() },
            // They are checked in ChatMember
            Exception::RemoveObjectFromChecking { object: "ChatMemberOwner".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ChatMemberAdministrator".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ChatMemberMember".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ChatMemberRestricted".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ChatMemberLeft".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ChatMemberBanned".to_owned() },
            // They are a part of ReactionType
            Exception::RemoveObjectFromChecking { object: "ReactionTypeEmoji".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ReactionTypeCustomEmoji".to_owned() },
            Exception::RemoveObjectFromChecking { object: "ReactionTypePaid".to_owned() },
            // They are a part of BotCommandScope
            Exception::RemoveObjectFromChecking { object: "BotCommandScopeDefault".to_owned() },
            Exception::RemoveObjectFromChecking {
                object: "BotCommandScopeAllPrivateChats".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "BotCommandScopeAllGroupChats".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "BotCommandScopeAllChatAdministrators".to_owned(),
            },
            Exception::RemoveObjectFromChecking { object: "BotCommandScopeChat".to_owned() },
            Exception::RemoveObjectFromChecking {
                object: "BotCommandScopeChatAdministrators".to_owned(),
            },
            Exception::RemoveObjectFromChecking { object: "BotCommandScopeChatMember".to_owned() },
            // They are a part of MenuButton
            Exception::RemoveObjectFromChecking { object: "MenuButtonCommands".to_owned() },
            Exception::RemoveObjectFromChecking { object: "MenuButtonWebApp".to_owned() },
            Exception::RemoveObjectFromChecking { object: "MenuButtonDefault".to_owned() },
            // They are a part of RevenueWithdrawalState
            Exception::RemoveObjectFromChecking {
                object: "RevenueWithdrawalStatePending".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "RevenueWithdrawalStateFailed".to_owned(),
            },
            // They are a part of TransactionPartner
            Exception::RemoveObjectFromChecking {
                object: "TransactionPartnerTelegramAds".to_owned(),
            },
            Exception::RemoveObjectFromChecking { object: "TransactionPartnerOther".to_owned() },
            // They are checked with PassportElementError, and they don't have a `message` field,
            // which PassportElementError has
            Exception::RemoveObjectFromChecking {
                object: "PassportElementErrorDataField".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "PassportElementErrorFrontSide".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "PassportElementErrorReverseSide".to_owned(),
            },
            Exception::RemoveObjectFromChecking { object: "PassportElementErrorSelfie".to_owned() },
            Exception::RemoveObjectFromChecking { object: "PassportElementErrorFile".to_owned() },
            Exception::RemoveObjectFromChecking { object: "PassportElementErrorFiles".to_owned() },
            Exception::RemoveObjectFromChecking {
                object: "PassportElementErrorTranslationFile".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "PassportElementErrorTranslationFiles".to_owned(),
            },
            Exception::RemoveObjectFromChecking {
                object: "PassportElementErrorUnspecified".to_owned(),
            },
        ]);

        objects_exceptions.extend(vec![
            Exception::RenameCheckingObject {
                api_object_name: "ReplyKeyboardMarkup".to_owned(),
                rust_object_name: "KeyboardMarkup".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "ReplyKeyboardRemove".to_owned(),
                rust_object_name: "KeyboardRemove".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "InputTextMessageContent".to_owned(),
                rust_object_name: "InputMessageContentText".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "InputLocationMessageContent".to_owned(),
                rust_object_name: "InputMessageContentLocation".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "InputVenueMessageContent".to_owned(),
                rust_object_name: "InputMessageContentVenue".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "InputContactMessageContent".to_owned(),
                rust_object_name: "InputMessageContentContact".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "InputInvoiceMessageContent".to_owned(),
                rust_object_name: "InputMessageContentInvoice".to_owned(),
            },
            Exception::RenameCheckingObject {
                api_object_name: "InputRichMessageContent".to_owned(),
                rust_object_name: "InputMessageContentRichMessage".to_owned(),
            },
        ]);

        let api_schema = get_api_schema();
        let tagged_members = api_schema
            .objects
            .iter()
            .filter_map(|object| match &object.data {
                ObjectData::AnyOf { any_of } => Some(any_of),
                _ => None,
            })
            .flatten()
            .filter_map(|kind| match &kind.0 {
                Kind::Reference { reference } => Some(reference.as_str()),
                _ => None,
            })
            .collect::<std::collections::HashSet<_>>();
        for object in &api_schema.objects {
            if tagged_members.contains(object.name.as_str()) || object.name == "InputMediaVoiceNote"
            {
                if let ObjectData::Properties { properties } = &object.data {
                    if properties.iter().any(|field| {
                        field.name == "type"
                            && matches!(field.kind.0, Kind::String { default: Some(_), .. })
                    }) {
                        exceptions.extend(vec![Exception::IgnoreObjectField {
                            object: object.name.clone(),
                            field_name: "type".into(),
                        }]);
                    }
                }
            }
        }

        let mut string_exceptions = String::new();

        for exception in exceptions.exceptions {
            string_exceptions = format!("{}, {string_exceptions}", exception.to_eval_rust());
        }

        let mut string_check_objects = String::new();
        for object in api_schema.objects {
            if objects_exceptions.is_object_removed_from_checking(object.name.clone()) {
                continue;
            }

            let mut rust_object_name = object.name.clone();

            if let Some(renamed) = objects_exceptions.get_renamed(object.name.clone()) {
                rust_object_name = renamed
            }
            string_check_objects = format!(
                "{string_check_objects}\n    check_object(api_schema.clone(), \
                 schema_for!({rust_object_name}), \"{}\".to_owned(), &mut errors, &exceptions);",
                object.name
            )
        }

        let mut contents = format!(
            "
//! Generated by `{generator}`, do not edit by hand.

use crate::types::*;
use crate::codegen::schema_check::rust_types_check_codegen::*;
use crate::codegen::schema_check::api_schema::*;
use schemars::schema_for;

#[test]
fn test_rust_objects() {{
    let api_schema = get_api_schema();
    
    let exceptions = Exceptions::new(vec![{string_exceptions}]);
    
    let mut errors = vec![];
    
    {string_check_objects}

    if !errors.is_empty() {{
        let mut errors_string = String::new();
        for (i, error) in errors.iter().enumerate() {{
            errors_string = format!(\"{{errors_string}}\\n\\n{{}}. {{error}}\", i + 1);
        }}
        panic!(\"custom_v2.json does not match the rust types. The errors \
             are:\\n\\n{{errors_string}}\",);
    }}
}}
"
        );

        contents = reformat(contents);
        ensure_file_contents(&codegen_path, &contents);
    }
}
