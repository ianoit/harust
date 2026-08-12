use sea_orm_migration::prelude::*;

mod m20260811_115658_create_users_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // AUTO-GENERATED-MIGRATIONS-START
            Box::new(m20260811_115658_create_users_table::Migration),
            // AUTO-GENERATED-MIGRATIONS-END
        ]
    }
}
