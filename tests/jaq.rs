#![cfg(feature = "jaq")]
use anyhow::Error;
use immutable_json::{
    api::Value,
    jaq::{FileResolver, Filter},
    object::Object,
};
use std::{fs, path::PathBuf};

#[test]
fn bad_script() -> Result<(), Error> {
    let script = load_script("bad_script.jq")?;

    assert!(
        Filter::compile_with_resolver(&script, &FileResolver::new(&PathBuf::from(boundary()))?)
            .is_err()
    );
    Ok(())
}

fn boundary() -> String {
    env!("CARGO_MANIFEST_DIR").to_string() + "/tests/files/jaq/"
}

#[test]
fn good_script() -> Result<(), Error> {
    assert_eq!(
        Value::Object(
            Object::new()
                .add_string("test", "test")
                .add_string("nested", "nested")
        ),
        Filter::compile_with_resolver(
            &load_script("good_script.jq")?,
            &FileResolver::new(&PathBuf::from(boundary()))?
        )?
        .run(&Value::Object(Object::new()))?
    );

    Ok(())
}

fn load_script(filename: &str) -> Result<String, Error> {
    Ok(fs::read_to_string(boundary() + filename)?)
}
