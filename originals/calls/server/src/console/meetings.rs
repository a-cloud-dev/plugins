use acloud_core::Cloud;
use laravel::prelude::Inject;

pub async fn expire_requests(cloud: Inject<Cloud>) -> laravel::Result<()> {
    let expired = cloud.calls.expire_pending().await?;
    tracing::info!(expired, "stale meeting requests removed");
    Ok(())
}
