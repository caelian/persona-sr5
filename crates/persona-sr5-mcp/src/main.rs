use std::error::Error;

use persona_sr5_core::profiles::Profiles;
use persona_sr5_core::rules::{Rules, data_dir};
use persona_sr5_mcp::Server;
use rmcp::{ServiceExt, transport::stdio};

/// Serves on standard input and output until the client closes them.
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let rules = Rules::load(&data_dir()).map_err(|errors| {
        let errors: Vec<_> = errors.iter().map(ToString::to_string).collect();
        errors.join("\n")
    })?;
    Server::new(rules.into(), Profiles::load)
        .serve(stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
