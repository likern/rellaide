use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::paths::BivenPaths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageRecord {
    pub id: i64,
    pub name: String,
    pub image_path: PathBuf,
    pub root_hash: String,
    pub root_hash_signature_path: Option<PathBuf>,
    pub verity_data_path: Option<PathBuf>,
    pub pg_major: u16,
    pub pg_bin_dir: String,
}

#[derive(Debug, Clone)]
pub struct ImportedImage {
    pub name: String,
    pub image_path: PathBuf,
    pub root_hash: String,
    pub root_hash_signature_path: Option<PathBuf>,
    pub verity_data_path: Option<PathBuf>,
    pub pg_major: u16,
    pub pg_bin_dir: String,
}

impl ImportedImage {
    pub fn import_into_store(
        paths: &BivenPaths,
        name: &str,
        image: &Path,
        root_hash_file: &Path,
        root_hash_signature: Option<&Path>,
        verity_data: Option<&Path>,
        pg_major: u16,
    ) -> Result<Self> {
        for required in [image, root_hash_file] {
            if !required.is_file() {
                bail!("required file does not exist: {}", required.display());
            }
        }

        let image_dir = paths.managed_image_dir(name);
        std::fs::create_dir_all(&image_dir)
            .with_context(|| format!("failed to create {}", image_dir.display()))?;

        let managed_image = image_dir.join("root.raw");
        let managed_root_hash = image_dir.join("root.roothash");
        std::fs::copy(image, &managed_image).with_context(|| {
            format!(
                "failed to copy image {} -> {}",
                image.display(),
                managed_image.display()
            )
        })?;
        std::fs::copy(root_hash_file, &managed_root_hash).with_context(|| {
            format!(
                "failed to copy roothash {} -> {}",
                root_hash_file.display(),
                managed_root_hash.display()
            )
        })?;

        let managed_signature = if let Some(signature) = root_hash_signature {
            if !signature.is_file() {
                bail!("signature file does not exist: {}", signature.display());
            }
            let target = image_dir.join("root.roothash.p7s");
            std::fs::copy(signature, &target).with_context(|| {
                format!(
                    "failed to copy signature {} -> {}",
                    signature.display(),
                    target.display()
                )
            })?;
            Some(target)
        } else {
            None
        };

        let managed_verity = if let Some(verity) = verity_data {
            if !verity.is_file() {
                bail!("verity data file does not exist: {}", verity.display());
            }
            let target = image_dir.join("root.verity");
            std::fs::copy(verity, &target).with_context(|| {
                format!(
                    "failed to copy verity data {} -> {}",
                    verity.display(),
                    target.display()
                )
            })?;
            Some(target)
        } else {
            None
        };

        let root_hash = std::fs::read_to_string(&managed_root_hash)
            .with_context(|| format!("failed to read {}", managed_root_hash.display()))?
            .trim()
            .to_owned();

        if root_hash.is_empty() {
            bail!("root hash file {} is empty", managed_root_hash.display());
        }

        Ok(Self {
            name: name.to_owned(),
            image_path: managed_image,
            root_hash,
            root_hash_signature_path: managed_signature,
            verity_data_path: managed_verity,
            pg_major,
            pg_bin_dir: format!("/usr/pgsql-{pg_major}/bin"),
        })
    }
}
