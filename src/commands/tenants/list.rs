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

    table.set_header(vec![
        comfy_table::Cell::new("Type"),
        comfy_table::Cell::new("Name").add_attribute(comfy_table::Attribute::Bold),
        comfy_table::Cell::new("Created Date/Time"),
    ]);

    for tenant in tenants {
        table.add_row(vec![
            comfy_table::Cell::new(tenant.provider.as_str()),
            comfy_table::Cell::new(&tenant.name)
                .add_attribute(comfy_table::Attribute::Bold)
                .fg(comfy_table::Color::Cyan),
            comfy_table::Cell::new(&tenant.created_at.to_string()),
        ]);
    }

    println!("{table}");
    Ok(())
}
