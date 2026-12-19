// The database's map, read once when the page first needs it: every column of every table, view and materialized view
// (the SQL editor's completions) and every foreign key (the relationship diagram). One query each, user schemas only.

use serde_json::json;

use super::{Connection, pool_error, query_error};
use crate::constant::MAP_COLUMNS_MAX;

const COLUMNS: &str = "SELECT n.nspname::text, c.relname::text, a.attname::text, format_type(a.atttypid, a.atttypmod)
    FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE c.relkind IN ('r','p','v','m') AND NOT c.relispartition AND a.attnum > 0 AND NOT a.attisdropped
      AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_(toast|temp_)'
    ORDER BY n.nspname, c.relname, a.attnum
    LIMIT $1";

const LINKS: &str = "SELECT n.nspname::text, c.relname::text, rn.nspname::text, r.relname::text, con.conname::text,
           ARRAY(SELECT a.attname::text FROM unnest(con.conkey) WITH ORDINALITY k(num, i) JOIN pg_attribute a ON a.attrelid = con.conrelid AND a.attnum = k.num ORDER BY k.i),
           ARRAY(SELECT a.attname::text FROM unnest(con.confkey) WITH ORDINALITY k(num, i) JOIN pg_attribute a ON a.attrelid = con.confrelid AND a.attnum = k.num ORDER BY k.i)
    FROM pg_constraint con
    JOIN pg_class c ON c.oid = con.conrelid JOIN pg_namespace n ON n.oid = c.relnamespace
    JOIN pg_class r ON r.oid = con.confrelid JOIN pg_namespace rn ON rn.oid = r.relnamespace
    WHERE con.contype = 'f' AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_(toast|temp_)'
    ORDER BY 1, 2, 5";

pub async fn map(connection: &Connection) -> Result<Vec<u8>, String> {
    let client = connection.pool.get().await.map_err(pool_error)?;
    let limit = MAP_COLUMNS_MAX as i64 + 1;
    let parameters: [&(dyn tokio_postgres::types::ToSql + Sync); 1] = [&limit];
    let (columns, links) = tokio::try_join!(client.query(COLUMNS, &parameters), client.query(LINKS, &[])).map_err(query_error)?;
    let is_cut = columns.len() > MAP_COLUMNS_MAX;
    let columns: Vec<_> = columns.iter().take(MAP_COLUMNS_MAX).map(|row| json!([row.get::<_, String>(0), row.get::<_, String>(1), row.get::<_, String>(2), row.get::<_, String>(3)])).collect();
    let links: Vec<_> = links
        .iter()
        .map(|row| {
            json!({"schema": row.get::<_, String>(0), "table": row.get::<_, String>(1), "to_schema": row.get::<_, String>(2), "to_table": row.get::<_, String>(3),
                   "name": row.get::<_, String>(4), "columns": row.get::<_, Vec<String>>(5), "to_columns": row.get::<_, Vec<String>>(6)})
        })
        .collect();
    Ok(json!({"columns": columns, "links": links, "is_cut": is_cut}).to_string().into_bytes())
}
