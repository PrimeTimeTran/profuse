use crate::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct Kontex {
	platform: Platform,
	app: App,
}

impl Kontex {
	pub fn new(app: App) -> Result<Self> {
		let platform = if cfg!(target_os = "macos") {
			Platform::MacOS
		} else if cfg!(target_os = "windows") {
			Platform::Windows
		} else if cfg!(target_os = "linux") {
			Platform::Linux
		} else {
			return Err(anyhow!("unsupported platform"));
		};
		Ok(Self { platform, app })
	}
	pub fn session_read(&self, name: &str) -> Result<String> {
		let path = self.path(FW::Session)?.join(name);
		FS::read(path)
	}
	pub fn session_write(&self, title: &str, contents: impl AsRef<[u8]>) -> Result<PathBuf> {
		let sessions = FS::ensure_dir(self.path(FW::Session)?)?;
		let date = Local::now().format("%Y-%m-%d");
		let path = sessions.join(format!("{date}.{title}"));
		FS::write(&path, contents)?;
		Ok(path)
	}
	pub fn session_load<T>(&self) -> Result<Option<T>>
	where
		T: serde::de::DeserializeOwned,
	{
		let path = self.path(FW::Log)?.join("sdlc.current.json");
		FS::load(path)
	}
	pub fn session_save<T>(&self, value: &T) -> Result<()>
	where
		T: serde::Serialize,
	{
		let path = self.path(FW::Log)?.join("sdlc.current.json");

		tracing::info!(
				path = %path.display(),
				parent_exists = path.parent().is_some_and(|p| p.exists()),
				"Saving SDLC session"
		);
		FS::save(path, value)
	}
	pub fn log_read(&self, name: &str) -> Result<String> {
		let path = self.path(FW::Log)?.join(name);
		FS::read(path)
	}
	pub fn log_write(&self, name: &str, contents: impl AsRef<[u8]>) -> Result<PathBuf> {
		let log = FS::ensure_dir(self.path(FW::Log)?)?;
		let path = log.join(name);
		FS::write(&path, contents)?;
		Ok(path)
	}
	pub fn path(self, fw: FW) -> Result<PathBuf> {
		self.app.fw(fw)
	}
	pub fn keybindings(self, root: PathBuf) -> Result<PathBuf> {
		match (self.platform, self.app) {
			(Platform::MacOS, App::Zed) => Ok(root.join("apps/zed/keybindings")),
			(Platform::Windows, App::Zed) => Ok(root.join("apps/zed/keybindings")),
			(Platform::MacOS, App::VSCode) => Ok(root.join("apps/vscode/keybindings")),
			(Platform::Windows, App::VSCode) => Ok(root.join("apps/vscode/keybindings")),
			_ => Err(anyhow!(
				"keybindings not supported for {:?} on {:?}",
				self.app,
				self.platform
			)),
		}
	}
}
