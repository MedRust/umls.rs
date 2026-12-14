//! An example to fetch UMLS atom children.

use clap::Parser;
use umls_client::{children::Children, core::aui::Aui, types};
use umls_http::reqwest::Client;

mod common;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = env_logger::builder().try_init();

    let args = common::Args::parse();
    let umls_config = common::config_from_args(args)?;

    let client = Client::default();
    let aui = "A10134087".parse::<Aui>()?;

    let response = Children::<_, types::Atom, _>::new(aui)
        .with_client(client)
        .fetch(&umls_config)
        .await;

    println!("Response: {:#?}", response);

    Ok(())
}
