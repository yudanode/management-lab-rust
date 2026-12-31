use laravel::db::Transaction;


pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE users ADD COLUMN role VARCHAR(20) NOT NULL DEFAULT 'mahasiswa'")
            .statement()
            .await?;

    tx.query("
    CREATE TABLE items (
            id BIGSERIAL PRIMARY KEY,
            code VARCHAR(30) NOT NULL UNIQUE,
            name VARCHAR(100) NOT NULL,
            stock INTEGER NOT NULL DEFAULT 0 CHECK (stock >= 0),
            description TEXT,
            created_at TIMESTAMPTZ DEFAULT now(),
            updated_at TIMESTAMPTZ DEFAULT now()
            )
            ",)
            .statement()
            .await?;

    tx.query("CREATE TABLE loans (
            id BIGSERIAL PRIMARY KEY,
            user_id BIGINT NOT NULL REFERENCES users(id),
            item_id BIGINT NOT NULL REFERENCES items(id),
            quantity INTEGER NOT NULL CHECK (quantity > 0),
            status VARCHAR(20) NOT NULL DEFAULT 'menunggu'
                CHECK (status IN ('menunggu','dipinjam','dikembalikan','ditolak')),
            borrowed_at TIMESTAMPTZ,
            due_at TIMESTAMPTZ,
            returned_at TIMESTAMPTZ,
            note TEXT,
            created_at TIMESTAMPTZ DEFAULT now(),
            updated_at TIMESTAMPTZ DEFAULT now()
    )",)
            .statement()
            .await?;


            Ok(())
}