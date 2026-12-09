use laravel::db::seeder;

mod demo;
mod reference;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    reference::seed().await?;
    demo::seed().await?;

    Ok(())
}
