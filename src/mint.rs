use super::*;
use std::{os::unix::fs::symlink, process::Command};
const KEYS: [&str; 6] = [
    "enabled-applets",
    "panels-height",
    "panels-autohide",
    "panels-show-delay",
    "panels-hide-delay",
    "name",
];
type State = [String; 6];
fn settings(key: &str, value: Option<&str>) -> Res<String> {
    let mut cmd = Command::new("gsettings");
    cmd.args([
        if value.is_some() { "set" } else { "get" },
        if key == "name" {
            "org.cinnamon.theme"
        } else {
            "org.cinnamon"
        },
        key,
    ]);
    if let Some(v) = value {
        cmd.arg(v);
    }
    let o = cmd.output()?;
    if !o.status.success() {
        return Err(format!("{key} • {}", String::from_utf8_lossy(&o.stderr)).into());
    }
    Ok(String::from_utf8(o.stdout)?.trim().into())
}
fn list(raw: &str) -> Res<Vec<String>> {
    if raw.contains(['\\', '"']) {
        return Err("Format GSettings khusus tidak didukung".into());
    }
    Ok(serde_json::from_str(
        &raw.trim_start_matches("@as ").replace(39 as char, "\""),
    )?)
}
pub fn panels() -> Res<Vec<String>> {
    let p: Vec<_> = list(&settings("panels-enabled", None)?)?
        .into_iter()
        .filter(|x| x.ends_with(":bottom") || x.ends_with(":top"))
        .collect();
    if p.is_empty() {
        return Err("Panel horizontal tidak ditemukan".into());
    }
    Ok(p)
}
fn read() -> Res<State> {
    let mut s = State::default();
    for (i, k) in KEYS.iter().enumerate() {
        s[i] = settings(k, None)?
    }
    Ok(s)
}
fn commit(old: &State, new: &State) -> Res<()> {
    let mut done = Vec::new();
    for i in 0..KEYS.len() {
        if old[i] == new[i] {
            continue;
        }
        if let Err(e) = settings(KEYS[i], Some(&new[i])) {
            for j in done.into_iter().rev() {
                let j: usize = j;
                settings(KEYS[j], Some(&old[j]))?;
            }
            return Err(e);
        }
        done.push(i);
    }
    Ok(())
}
fn arrange(items: &mut [String], id: &str, t: &Theme) -> Res<()> {
    let mut rows = Vec::new();
    let mut found = false;
    for (i, item) in items.iter().enumerate() {
        let f: Vec<_> = item.split(':').collect();
        if f[0] != format!("panel{id}") {
            continue;
        }
        if f.len() < 5 {
            return Err("Data applet tidak lengkap".into());
        }
        let app = f[3].trim_start_matches('!');
        let zone = if matches!(
            app,
            "grouped-window-list@cinnamon.org"
                | "window-list@cinnamon.org"
                | "panel-launchers@cinnamon.org"
        ) {
            found = true;
            t.zone.as_str()
        } else if t.tray
            && matches!(
                app,
                "calendar@cinnamon.org"
                    | "systray@cinnamon.org"
                    | "xapp-status@cinnamon.org"
                    | "network@cinnamon.org"
                    | "power@cinnamon.org"
                    | "sound@cinnamon.org"
                    | "notifications@cinnamon.org"
                    | "keyboard@cinnamon.org"
                    | "bluetooth@cinnamon.org"
                    | "printers@cinnamon.org"
            )
        {
            "right"
        } else if t.menu && app == "menu@cinnamon.org" {
            "center"
        } else {
            f[1]
        };
        rows.push((
            zone.to_owned(),
            zone != f[1],
            f[2].parse::<u32>()?,
            i,
            f[3..].join(":"),
        ));
    }
    if !found {
        return Err("Tambahkan applet Grouped window list di panel ini terlebih dahulu.".into());
    }
    rows.sort();
    let mut last = String::new();
    let mut pos = 0;
    for (z, _, _, i, tail) in rows {
        if z != last {
            pos = 0;
            last = z.clone()
        }
        items[i] = format!("panel{id}:{z}:{pos}:{tail}");
        pos += 1;
    }
    Ok(())
}
fn make_theme(old: &str, t: &Theme) -> Res<String> {
    let home = PathBuf::from(std::env::var("HOME")?);
    let root = home.join(".themes");
    fs::create_dir_all(&root)?;
    let mut base = old.trim_matches(&['\'', '"'][..]).to_owned();
    if base.starts_with("Laras-") && !base.contains('/') {
        base = fs::read_to_string(root.join(&base).join("asal"))?;
    }
    if base.contains('/') || base == ".." || base == "." {
        return Err("Nama tema tidak valid".into());
    }
    let name = format!(
        "Laras-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    let dir = root.join(&name);
    fs::create_dir(&dir)?;
    fs::write(dir.join("asal"), &base)?;
    let dest = dir.join("cinnamon");
    fs::create_dir(&dest)?;
    let mut css = String::new();
    if !base.is_empty() {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or(home.join(".local/share"));
        let src = [
            data.join("themes"),
            root,
            "/usr/local/share/themes".into(),
            "/usr/share/themes".into(),
        ]
        .into_iter()
        .map(|p| p.join(&base).join("cinnamon"))
        .find(|p| p.join("cinnamon.css").is_file())
        .ok_or("Berkas tema Cinnamon aktif tidak ditemukan")?;
        css = fs::read_to_string(src.join("cinnamon.css"))?;
        for f in fs::read_dir(src)? {
            let f = f?;
            if f.file_name() != "cinnamon.css" {
                symlink(f.path(), dest.join(f.file_name()))?
            }
        }
    }
    css.push_str(&style(t));
    fs::write(dest.join("cinnamon.css"), css)?;
    Ok(format!("'{name}'"))
}
fn style(t: &Theme) -> String {
    let [r, g, b] = t.bg;
    let a = t.opacity as f32 / 100.;
    let [x, y, z] = t.fg;
    let [u, v, w] = t.accent;
    let radius = t.radius;
    let border = t.border;
    format!("\n#panel, #panel.panel-bottom, #panel.panel-top {{
 background-image: none; background-gradient-direction: none;
 background-color: rgba({r},{g},{b},{a:.2}); color: rgb({x},{y},{z});
 border: {border}px solid rgb({u},{v},{w}); border-radius: {radius}px; box-shadow: none;
 }}
 #panel .applet-label, #panel .applet-icon, #panel .applet-box {{ color: rgb({x},{y},{z}); }}
 #panel .applet-box:hover, #panel .grouped-window-list-item-box:hover {{ background-color: rgba({u},{v},{w},0.38); }}\n")
}
pub fn apply(panel: &str, t: &Theme) -> Res<()> {
    if !panels()?.iter().any(|p| p == panel) {
        return Err("Panel berubah. Buka kembali Laras.".into());
    }
    let id = panel.split(':').next().unwrap();
    let old = read()?;
    let mut new = old.clone();
    if t.layout {
        let mut items = list(&old[0])?;
        arrange(&mut items, id, t)?;
        new[0] = serde_json::to_string(&items)?;
    }
    if t.behavior {
        for (i, val) in [
            t.height.to_string(),
            t.hide.clone(),
            t.show_ms.to_string(),
            t.hide_ms.to_string(),
        ]
        .iter()
        .enumerate()
        {
            let mut v = list(&old[i + 1])?;
            v.retain(|x| !x.starts_with(&format!("{id}:")));
            v.push(format!("{id}:{val}"));
            new[i + 1] = serde_json::to_string(&v)?;
        }
    }
    if t.paint {
        new[5] = make_theme(&old[5], t)?;
    }
    let path = data_dir()?;
    if !path.join("awal.json").exists() {
        save("awal.json", &old)?
    }
    save("terakhir.json", &old)?;
    commit(&old, &new)
}
pub fn restore(file: &str) -> Res<()> {
    let state: State = serde_json::from_slice(&fs::read(data_dir()?.join(file))?)?;
    commit(&read()?, &state)
}
#[test]
fn layout() {
    let mut v=list("['panel1:left:2:grouped-window-list@cinnamon.org:9:orient','panel1:right:0:sound@cinnamon.org:1','panel1:left:3:calendar@cinnamon.org:2','panel2:left:3:window-list@cinnamon.org:4']").unwrap();
    let mut t = Theme::default();
    t.tray = true;
    arrange(&mut v, "1", &t).unwrap();
    assert_eq!(
        v[0],
        "panel1:center:0:grouped-window-list@cinnamon.org:9:orient"
    );
    assert!(v[2].starts_with("panel1:right:1:"));
    assert!(v[3].starts_with("panel2:left:3:"));
    let prev = v.clone();
    arrange(&mut v, "1", &t).unwrap();
    assert_eq!(prev, v);
}
#[test]
fn simulation() -> Res<()> {
    let root = std::env::temp_dir().join(format!("laras-test-{}", std::process::id()));
    fs::create_dir(&root)?;
    let src = root.join(".themes/Mock/cinnamon");
    fs::create_dir_all(&src)?;
    fs::write(src.join("cinnamon.css"), "/* base */")?;
    assert!(Command::new("glib-compile-schemas")
        .arg("--targetdir")
        .arg(&root)
        .arg("tests")
        .status()?
        .success());
    std::env::set_var("GSETTINGS_SCHEMA_DIR", &root);
    std::env::set_var("GSETTINGS_BACKEND", "keyfile");
    std::env::set_var("HOME", &root);
    std::env::set_var("XDG_CONFIG_HOME", &root);
    super::smoke_gui();
    let start = read()?;
    assert_eq!(start[5], "'Mock'");
    let mut t = Theme::default();
    t.behavior = true;
    t.opacity = 0;
    let panel = panels()?[0].clone();
    apply(&panel, &t)?;
    let first = read()?;
    assert!(first[0].contains("panel1:center:0:grouped"));
    assert_eq!(first[1], "['1:44']");
    let css = fs::read_to_string(
        root.join(".themes")
            .join(first[5].trim_matches(39 as char))
            .join("cinnamon/cinnamon.css"),
    )?;
    assert!(css.contains("rgba(15,25,39,0.00)") && css.contains("base"));
    t.opacity = 99;
    apply(&panel, &t)?;
    assert_ne!(read()?, first);
    restore("terakhir.json")?;
    assert_eq!(read()?, first);
    restore("awal.json")?;
    assert_eq!(read()?, start);
    fs::remove_dir_all(root)?;
    Ok(())
}
