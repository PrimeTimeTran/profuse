use crate::prelude::*;

pub async fn sleep(duration: Duration) {
	#[cfg(not(target_arch = "wasm32"))]
	tokio::time::sleep(duration).await;

	#[cfg(target_arch = "wasm32")]
	gloo_timers::future::TimeoutFuture::new(duration.as_millis() as u32).await;
}

#[derive(Clone, Debug, Serialize, Deserialize, Hash)]
pub struct Inode;
