//! The fast answer to "is it the directory or is it us": reads the root DSE
//! straight from the server, with the same settings the backend uses.

use anyhow::Result;
use ldap_backend::{directory, settings};

#[tokio::main]
async fn main() -> Result<()> {
    let url = std::env::args()
        .nth(1)
        .or_else(|| settings::var("LDAP_APP_URL"))
        .expect("LDAP_APP_URL has a default");
    for ctx in directory::naming_contexts(&url).await? {
        println!("{ctx}");
    }
    Ok(())
}
