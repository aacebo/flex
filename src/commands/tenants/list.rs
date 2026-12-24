use flex_core::Context;
use flex_storage::system::SystemStorageContext;

use crate::Error;

pub async fn run(context: &Context) -> Result<(), Error> {
    let system_storage = context.try_system_storage().await.map_err(Error::Context)?;
    let tenants = system_storage
        .tenants()
        .get()
        .await
        .map_err(|err| Error::Database(err.into()))?;

    let mut table = comfy_table::Table::new();
    table.set_header(vec!["Type", "Name", "Created Date/Time"]);

    for tenant in tenants {
        table.add_row(vec![tenant.provider.as_str(), &tenant.name, &tenant.created_at.to_string()]);
    }

    println!("{table}");
    Ok(())
}
