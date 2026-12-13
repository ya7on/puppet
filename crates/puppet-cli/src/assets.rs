//! Resolve material names against declared PNGs before reading external images.
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
};

use puppet_core::MaterialTextures;
use puppet_gltf::{TextureInput, Textures};
use puppet_texture::{RgbImage, Size};

use crate::{error::CliError, output, report};

pub struct Assets {
    pub paths: HashSet<PathBuf>,
    pub maps: Maps,
}

pub struct Maps {
    pub textures: Textures,
    // One generated output can be referenced under several material spellings.
    references: HashMap<String, Vec<String>>,
}

impl Maps {
    pub fn supply(&mut self, output: &str, image: RgbImage) -> Result<(), String> {
        if let Some(names) = self.references.remove(output) {
            let image = Arc::new(image);
            for name in names {
                self.textures.supply(&name, image.clone())?;
            }
        }
        Ok(())
    }
}

pub fn load<'a>(
    input: &Path,
    materials: impl Iterator<Item = MaterialTextures>,
    generated: impl Iterator<Item = (&'a str, Size)>,
) -> Result<Assets, ExitCode> {
    let mut outputs = HashMap::new();
    for (name, size) in generated {
        let path = output::relative_to_source(input, name);
        let key = output::publication_path(&path).map_err(report)?;
        outputs.insert(key, (name, size));
    }

    let mut paths = HashSet::new();
    let mut references = HashMap::<String, Vec<String>>::new();
    let textures = Textures::prepare(materials, |name| {
        let path = output::relative_to_source(input, name);
        if let Some(&(output, size)) = generated_input(&outputs, &path) {
            references
                .entry(output.to_owned())
                .or_default()
                .push(name.to_owned());
            let (width, height) = size.dimensions();
            return Ok(TextureInput::Pending { width, height });
        }

        let path = path.canonicalize()?;
        if !path.metadata()?.is_file() {
            return Err(io::Error::other("expected a regular image file"));
        }
        let bytes = fs::read(&path)?;
        paths.insert(path);
        Ok(TextureInput::Encoded(bytes))
    })
    .map_err(|message| report(CliError::Texture(input, message)))?;
    Ok(Assets {
        paths,
        maps: Maps {
            textures,
            references,
        },
    })
}

fn generated_input<'a, T>(outputs: &'a HashMap<PathBuf, T>, path: &Path) -> Option<&'a T> {
    if outputs.is_empty() {
        return None;
    }
    let mut entry = output::publication_path(path).ok()?;
    let mut visited = HashSet::new();
    loop {
        // Publication replaces this entry even if it currently points elsewhere.
        if let Some(input) = outputs.get(&entry) {
            return Some(input);
        }
        let target = fs::read_link(&entry).ok()?;
        let next = entry.parent()?.join(target);
        if !visited.insert(entry) {
            return None;
        }
        entry = output::publication_path(&next).ok()?;
    }
}
