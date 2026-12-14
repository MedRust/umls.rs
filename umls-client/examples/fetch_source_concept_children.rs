//! An example to fetch UMLS atom children.

use clap::Parser;
use umls_client::{children::Children, dto::source::SourceConcept, types};
use umls_http::reqwest::Client;

mod common;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = env_logger::builder().try_init();

    let args = common::Args::parse();
    let umls_config = common::config_from_args(args)?;

    let client = Client::default();
    let source = "SNOMEDCT_US".parse()?;
    let code = "9468002".parse()?;
    let source_concept = SourceConcept::new(source, code);

    let response = Children::<_, types::Source, _>::new(source_concept)
        .with_client(client)
        .fetch(&umls_config)
        .await;

    println!("Response: {:#?}", response);

    Ok(())
}
