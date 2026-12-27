//! MCP server on the standard input and output, for an agent that links the videos to the mods.
//! It runs instead of the application, in a process that the agent starts and ends.

mod tools;

use std::sync::Arc;

use nexus_stats_core::AgentDesk;
use nexus_stats_core::clock::SystemClock;
use nexus_stats_core::nexus::NexusClient;
use rmcp::ServiceExt;
use rmcp::transport::stdio;

use tools::Desk;

/// Asks for the server instead of the window.
pub const ARGUMENT: &str = "--mcp";

type Failure = Box<dyn std::error::Error + Send + Sync>;

/// Returns when the agent closes the input. Nothing else may be written to the output.
pub fn serve(identifier: &str, version: &str) -> Result<(), Failure> {
    let directory = dirs::data_dir()
        .ok_or("the data folder of the system is unknown")?
        .join(identifier);
    let api = Arc::new(NexusClient::new(version)?);
    let desk = AgentDesk::new(&directory, api, Arc::new(SystemClock));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let served = runtime.block_on(async {
        Desk::new(desk).serve(stdio()).await?.waiting().await?;
        Ok(())
    });
    // A read of the input cannot be cancelled, and would keep the process alive.
    runtime.shutdown_background();
    served
}
