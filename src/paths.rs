use crate::prelude::*;

pub fn crate_root() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn ws_path() -> Result<PathBuf> {
	let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	loop {
		let cargo_toml = path.join("Cargo.toml");

		if cargo_toml.is_file() {
			let contents = fs::read_to_string(&cargo_toml)?;

			if contents.contains("[workspace]") {
				return Ok(path);
			}
		}

		if !path.pop() {
			break;
		}
	}

	anyhow::bail!("could not find workspace root")
}
