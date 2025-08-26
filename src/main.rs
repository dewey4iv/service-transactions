pub mod postgres;
pub mod repository;
pub mod service;

pub type BoxedError = Box<dyn std::error::Error + Send + Sync + 'static>;

#[tokio::main]
async fn main() -> Result<(), BoxedError> {
    println!("starting test...");

    // let repo = ();
    // let params = ();

    // service::register(repo, params).await?;

    Ok(())
}
