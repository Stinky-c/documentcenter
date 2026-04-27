use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table("users")
                    .if_not_exists()
                    .col(big_integer("id").primary_key().not_null().auto_increment())
                    .col(text("username").not_null())
                    .col(text("email").not_null())
                    .col(text("password_hash").not_null())
                    .col(date_time("created_at").not_null().extra("DEFAULT now()"))
                    .col(date_time("updated_on").not_null().extra("DEFAULT now()"))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table("users").to_owned())
            .await
    }
}
