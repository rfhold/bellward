//! Translate the range's WGSL for WebGL 2 without shipping a compiler to the browser.
use naga::{
    back::glsl,
    front::wgsl,
    valid::{Capabilities, ValidationFlags, Validator},
};
use serde_json::{Map, json};
use std::collections::BTreeMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bundle = Map::new();
    for shader in [
        include_str!("../web/ink.wgsl"),
        include_str!("../web/bloom.wgsl"),
    ] {
        let module = wgsl::parse_str(shader)?;
        let info =
            Validator::new(ValidationFlags::all(), Capabilities::empty()).validate(&module)?;
        for entry in &module.entry_points {
            let pipeline = glsl::PipelineOptions {
                shader_stage: entry.stage,
                entry_point: entry.name.clone(),
                multiview: None,
            };
            let mut options = glsl::Options {
                version: glsl::Version::Embedded {
                    version: 300,
                    is_webgl: true,
                },
                ..Default::default()
            };
            // Keep world Y up. Only the full-screen triangle flips its UV origin.
            if entry.name == "vertex" {
                options.writer_flags = glsl::WriterFlags::empty();
            }
            let mut source = String::new();
            let reflection = glsl::Writer::new(
                &mut source,
                &module,
                &info,
                &options,
                &pipeline,
                Default::default(),
            )?
            .write()?;
            let mut textures = BTreeMap::new();
            for (name, mapping) in reflection.texture_mapping {
                let binding = module.global_variables[mapping.texture]
                    .binding
                    .unwrap()
                    .binding;
                textures.insert(name, binding - 1);
            }
            bundle.insert(
                entry.name.clone(),
                json!({"source":source,"textures":textures}),
            );
        }
    }
    println!("{}", serde_json::Value::Object(bundle));
    Ok(())
}
