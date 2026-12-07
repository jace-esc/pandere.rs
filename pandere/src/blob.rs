use sha1::{Digest, Sha1};
 
// Mimics 40 hexidecimal character git blob id
// - id is comprised of header and content, both hashed
// - header is "blob <byte len of content> \0"
// - followed by content
fn blob_id(content: &[u8]) -> [u8; 20] {
    let header = format!("blob {}\0", content.len());

    let mut hasher = Sha1::new();
    hasher.update(header.as_bytes());
    hasher.update(content);
    hasher.finalize().into()
}

fn main() {
    // Hash: ce013625030ba8dba906f756967f9e9ca394464a
    for byte in blob_id(b"hello\n") {
        print!("{byte:02x}")
    }
    println!();
}
