//! What the tests share: folders of their own, and a server to talk to.
#![allow(dead_code)] // each test file uses only some of it

use printshop::web::{self, Handler, Limits};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// An empty folder that's removed afterwards.
pub struct TestFolder(PathBuf);

impl TestFolder {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("printshop-{}", printshop::clock::new_id(12)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, name: &str, contents: impl AsRef<[u8]>) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }

    pub fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }

    /// The names in the folder, or in one inside it.
    pub fn names(&self, inside: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.0.join(inside)) else { return Vec::new() };
        let mut names: Vec<_> = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn start(limits: Limits, handler: Arc<Handler>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || web::serve(&listener, limits, handler));
    address
}

pub fn connect(to: SocketAddr) -> TcpStream {
    let stream = TcpStream::connect(to).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream
}

/// Everything that comes back until the connection closes.
pub fn rest(mut stream: &TcpStream) -> String {
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    String::from_utf8_lossy(&answer).into_owned()
}

/// Sends exactly this, says that nothing more comes, and returns what comes back.
pub fn send(to: SocketAddr, raw: impl AsRef<[u8]>) -> String {
    let mut stream = connect(to);
    let _ = stream.write_all(raw.as_ref()); // it may be turned away before all of it is sent
    let _ = stream.shutdown(Shutdown::Write);
    rest(&stream)
}

pub fn status(answer: &str) -> u16 {
    answer.split(' ').nth(1).and_then(|status| status.parse().ok()).unwrap_or(0)
}

pub fn body(answer: &str) -> &str {
    answer.split_once("\r\n\r\n").map_or("", |(_, body)| body)
}

pub fn header<'a>(answer: &'a str, name: &str) -> Option<&'a str> {
    let head = answer.split("\r\n\r\n").next()?;
    head.lines().filter_map(|line| line.split_once(": ")).find(|(key, _)| *key == name).map(|(_, value)| value)
}

/// Writes a file that was last changed a while ago, so it counts as fully saved. A higher age is older.
pub fn write_old(path: &Path, contents: impl AsRef<[u8]>, age: i64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
    let at = std::time::UNIX_EPOCH + Duration::from_secs(u64::try_from(1_750_000_000 - age).unwrap());
    std::fs::File::options().write(true).open(path).unwrap().set_modified(at).unwrap();
}

/// A picture, as far as printshop looks at it.
pub fn png() -> Vec<u8> {
    [b"\x89PNG\r\n\x1a\n".as_slice(), &[0; 1000]].concat()
}

/// A ZIP file with these files in it.
pub fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let packed = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, contents) in files {
        archive.start_file(*name, packed).unwrap();
        archive.write_all(contents).unwrap();
    }
    archive.finish().unwrap().into_inner()
}

/// A 3MF the way Bambu Studio writes them, with one object printed in the first of two filaments.
pub fn make_3mf(shape: &str, settings: &[(&str, &str)]) -> Vec<u8> {
    let mut all = serde_json::json!({
        "filament_colour": ["#FF0000FF", "#00FF0080"],
        "filament_settings_id": ["Bambu PLA Basic @BBL P2S", "Bambu PETG Basic (0.4)"],
    });
    for (name, value) in settings {
        all[*name] = (*value).into();
    }
    zipped(&[
        ("3D/3dmodel.model", b"<model><metadata name=\"Title\">Puppy &amp;amp; co</metadata></model>"),
        ("3D/Objects/object_1.model", format!("<triangles>{shape}</triangles>").as_bytes()),
        ("Metadata/project_settings.config", all.to_string().as_bytes()),
        (
            "Metadata/model_settings.config",
            b"<config><object id=\"1\"><metadata key=\"name\" value=\"ears.stl\"/>\
              <metadata key=\"extruder\" value=\"1\"/></object><plate/></config>",
        ),
        ("Metadata/plate_1.png", &png()),
    ])
}
