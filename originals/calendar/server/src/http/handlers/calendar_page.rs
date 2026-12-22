use acloud_api::{CalendarSettings, CalendarView};
use acloud_core::Cloud;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::{Account, calendar_views};

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let calendars: Vec<CalendarView> = cloud
        .calendars
        .calendars(account.user.id)
        .await?
        .iter()
        .map(calendar_views::calendar)
        .collect();

    let settings: CalendarSettings =
        calendar_views::convert(&cloud.calendars.settings(account.user.id).await?)?;

    Ok(inertia::render(
        "calendar/Calendar",
        props! { calendars, settings },
    ))
}
