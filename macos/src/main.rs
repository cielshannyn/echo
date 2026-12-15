// SPDX-License-Identifier: GPL-3.0-only
use echo_core::{Db, model::TimeRange, stats};
use std::{env, error::Error, io, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

slint::include_modules!();

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn data_dir() -> io::Result<PathBuf> {
    if let Some(dir) = env::var_os("ECHO_DATA_DIR").filter(|s| !s.is_empty()) {
        return Ok(dir.into());
    }
    let home = env::var_os("HOME").filter(|s| !s.is_empty())
        .ok_or_else(|| io::Error::other("missing HOME"))?;
    let app_dir = option_env!("ECHO_BUILD_DATA_SUBDIR").unwrap_or("Echo");
    Ok(PathBuf::from(home).join("Library/Application Support").join(app_dir))
}

fn read_totals(db: &Db, end: i64) -> Result<(i64, i64, i64)> {
    let range = TimeRange { start: end - 86400, end };
    let seconds = stats::screen_secs(db.conn(), range)?;
    let input = stats::input_totals(db.conn(), range)?;
    Ok((seconds, input.keys, input.lclick + input.rclick + input.mclick))
}

fn main() -> Result<()> {
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--smoke")) {
        let db = Db::open_in_memory()?;
        assert_eq!(read_totals(&db, 100000)?, (0, 0, 0));
        println!("Echo SQLite OK, schema {}", db.schema_version()?);
        return Ok(());
    }
    let dir = data_dir()?;
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(&dir)?;
    let path = dir.join(echo_core::paths::DB_FILE);
    if !path.try_exists()? {
        drop(Db::open(&path)?);
    }
    let db = Db::open_readonly(&path)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
    let (seconds, keys, clicks) = read_totals(&db, now)?;
    drop(db);
    let ui = Dashboard::new()?;
    ui.global::<Theme>().set_font_family("PingFang SC".into());
    ui.set_total_minutes((seconds / 60) as i32);
    ui.set_summary(format!("按键 {keys} 次     ·     鼠标点击 {clicks} 次").into());
    ui.run()?;
    Ok(())
}

#[test]
fn clips_focus_and_respects_exclusions() -> Result<()> {
    use echo_core::model::{FlushBatch, FocusSpan, NewApp};
    let mut db = Db::open_in_memory()?;
    let id = db.ensure_app(&NewApp {
        exe_path: "bundle:org.example.fixture".into(),
        exe_name: "Fixture".into(),
        display_name: None,
        icon: None,
    }, 1)?;
    db.write_batch(&FlushBatch {
        focus: vec![FocusSpan { app_id: id, start_ts: 13500, end_ts: 13700 }],
        ..Default::default()
    })?;
    assert_eq!(read_totals(&db, 100000)?, (100, 0, 0));
    db.set_app_excluded(id, true)?;
    assert_eq!(read_totals(&db, 100000)?, (0, 0, 0));
    Ok(())
}
