//! # Hello
//!
//! A coroutine writing a greeting to a file and reading it back, run on an
//! application whose fs module is io-fs-std's, in a temporary directory.
//! README.md shows this file as is.

use std::{env, process};

use io_free::{app, io::Io, run::Run};
use io_fs::{
    FsAsk, FsError, FsIo,
    file::{FsFileWriteMode, FsFileWriteParams},
};

/// The protocol: no file of its own, only requests.
async fn hello<V: FsIo>(io: Io<V>, dir: String) -> Result<String, FsError> {
    let path = format!("{dir}/hello.txt");

    let params = FsFileWriteParams {
        path: path.clone(),
        bytes: b"hello world".to_vec(),
        mode: FsFileWriteMode::Create,
        private: false,
    };

    io.dir_create(dir.clone()).await?;
    io.file_write(params).await?;
    let bytes = io.file_read(path).await?;
    io.dir_remove(dir, true).await?;

    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

app! {
    fs: io_fs_std;
}

fn main() {
    let dir = env::temp_dir().join(format!("io-fs-std-hello-{}", process::id()));
    let dir = dir.to_string_lossy().into_owned();

    let mut app = App::new(&());
    println!("{}", app.run(|io| hello(io, dir)).unwrap());
}
