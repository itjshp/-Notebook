use tauri_plugin_sql::{Migration, MigrationKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let migrations = vec![Migration {
        version: 1,
        description: "create_notebook_valuation_tables",
        sql: r#"CREATE TABLE IF NOT EXISTS valuations (
  id TEXT PRIMARY KEY NOT NULL,
  created_at TEXT NOT NULL,
  payload_json TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_valuations_created_at ON valuations(created_at DESC);
CREATE TABLE IF NOT EXISTS app_settings (
  key TEXT PRIMARY KEY NOT NULL,
  value_json TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS custom_models (
  id TEXT PRIMARY KEY NOT NULL,
  created_at TEXT NOT NULL,
  payload_json TEXT NOT NULL
);
"#,
        kind: MigrationKind::Up,
    }];

    tauri::Builder::default()
        .plugin(
            tauri_plugin_sql::Builder::default()
                .add_migrations("sqlite:notebook-valuation.db", migrations)
                .build(),
        )
        .run(tauri::generate_context!())
        .expect("error while running Notebook Valuation Desktop");
}
