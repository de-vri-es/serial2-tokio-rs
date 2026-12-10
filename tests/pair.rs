#![cfg(unix)]

use assert2::{assert};
use serial2_tokio::SerialPort;
use tokio::io::AsyncReadExt;

#[tokio::test]
async fn open_pair() {
	assert!(let Ok((mut a, mut b)) = SerialPort::pair());
	assert!(let Ok(()) = a.write_all(b"Hello!").await);
	let mut buffer = [0; 6];
	assert!(let Ok(6) = b.read_exact(&mut buffer).await);
	assert!(&buffer == b"Hello!");

	assert!(let Ok(()) = b.write_all(b"Goodbye!").await);
	let mut buffer = [0; 8];
	assert!(let Ok(8) = a.read_exact(&mut buffer).await);
	assert!(&buffer == b"Goodbye!");
}

#[tokio::test]
async fn reconfigure_while_reading() {
	use std::sync::Arc;
	assert!(let Ok((a, b)) = SerialPort::pair());
	let a = Arc::new(a);

	// Keep a read pending on `a` while it is reconfigured through a shared reference.
	let reader = tokio::spawn({
		let a = a.clone();
		async move {
			let mut buffer = [0; 6];
			let mut read = 0;
			while read < buffer.len() {
				read += a.read(&mut buffer[read..]).await?;
			}
			Ok::<_, std::io::Error>(buffer)
		}
	});
	tokio::task::yield_now().await;

	assert!(let Ok(mut settings) = a.get_configuration());
	assert!(let Ok(()) = settings.set_baud_rate(19200));
	assert!(let Ok(()) = a.set_configuration(&settings));
	assert!(let Ok(19200) = a.get_configuration().and_then(|settings| settings.get_baud_rate()));

	// The pending read still completes after the reconfiguration.
	assert!(let Ok(()) = b.write_all(b"Hello!").await);
	assert!(let Ok(Ok(buffer)) = reader.await);
	assert!(&buffer == b"Hello!");
}
