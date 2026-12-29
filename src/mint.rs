use super::*;
use std::{os::unix::fs::symlink, process::Command};
const KEYS: [&str; 8] = [
    "enabled-applets",
    "panels-height",
    "panels-autohide",
    "panels-show-delay",
    "panels-hide-delay",
    "name",
    "panel-zone-icon-sizes",
    "panel-zone-symbolic-icon-sizes",
];
type State = [String; 8];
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
    let (surface, edge) = if t.glass {
        let [red, green, blue] = t.highlight();
        let blur = t.blur.min(16);
        (
            format!(
                "background-gradient-direction: vertical;
 background-gradient-start: rgba({red},{green},{blue},{a:.2});
 background-gradient-end: rgba({r},{g},{b},{a:.2});
 background-blur: {blur}px;"
            ),
            format!("rgba({u},{v},{w},0.50)"),
        )
    } else {
        (
            "background-gradient-direction: none; background-blur: 0px;".to_string(),
            format!("rgb({u},{v},{w})"),
        )
    };
    format!("\n#panel, #panel.panel-bottom, #panel.panel-top {{
 background-image: none;
 background-color: rgba({r},{g},{b},{a:.2}); color: rgb({x},{y},{z});
 {surface}
 border: {border}px solid {edge}; border-radius: {radius}px; box-shadow: none;
 }}
 #panel .applet-label, #panel .applet-icon, #panel .applet-box {{ color: rgb({x},{y},{z}); }}
 #panel .applet-box:hover, #panel .grouped-window-list-item-box:hover {{ background-color: rgba({u},{v},{w},0.38); }}\n")
}
fn resize(raw: &str, id: u32, zone: &str, px: u8, default: u8) -> Res<String> {
    if !matches!(zone, "left" | "center" | "right") {
        return Err("Zona ikon tidak valid".into());
    }
    let json = raw
        .strip_prefix(39 as char)
        .and_then(|v| v.strip_suffix(39 as char))
        .ok_or("Format ukuran ikon tidak dikenali")?;
    let mut rows: Vec<serde_json::Value> = serde_json::from_str(json)?;
    let i = rows
        .iter()
        .position(|r| r["panelId"] == id)
        .unwrap_or_else(|| {
            rows.push(
                serde_json::json!({"panelId":id,"left":default,"center":default,"right":default}),
            );
            rows.len() - 1
        });
    rows[i][zone] = px.into();
    Ok(format!("'{}'", serde_json::to_string(&rows)?))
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
    if t.icons || t.system {
        if t.icons {
            new[6] = resize(&old[6], id.parse()?, &t.zone, t.app_px.clamp(16, 56), 0)?;
        }
        if t.system {
            new[7] = resize(&old[7], id.parse()?, "right", t.sys_px.clamp(10, 50), 28)?;
        }
        let mut heights = list(&old[1])?;
        let prefix = format!("{id}:");
        let height = if t.behavior {
            t.height
        } else {
            heights
                .iter()
                .find_map(|v| v.strip_prefix(&prefix))
                .unwrap_or("40")
                .parse()?
        };
        if height < t.min_height() {
            heights.retain(|v| !v.starts_with(&prefix));
            heights.push(format!("{prefix}{}", t.min_height()));
            new[1] = serde_json::to_string(&heights)?;
        }
    }
    if t.paint {
        new[5] = make_theme(&old[5], t)?;
    }
    let path = data_dir()?;
    if !path.join("awal.json").exists() {
        save("awal.json", &old)?
    } else {
        let mut initial: Vec<String> = serde_json::from_slice(&fs::read(path.join("awal.json"))?)?;
        if initial.len() == 6 {
            initial.extend_from_slice(&old[6..]);
            save("awal.json", &initial)?;
        }
    }
    save("terakhir.json", &old)?;
    commit(&old, &new)
}
pub fn restore(file: &str) -> Res<()> {
    let current = read()?;
    let mut state: Vec<String> = serde_json::from_slice(&fs::read(data_dir()?.join(file))?)?;
    if state.len() == 6 {
        state.extend_from_slice(&current[6..]);
    }
    commit(
        &current,
        &state.try_into().map_err(|_| "Cadangan tidak valid")?,
    )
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
    save("awal.json", &start[..6].to_vec())?;
    t.behavior = true;
    t.system = true;
    t.sys_px = 34;
    t.opacity = 0;
    let panel = panels()?[0].clone();
    apply(&panel, &t)?;
    let first = read()?;
    assert!(first[0].contains("panel1:center:0:grouped"));
    assert_eq!(first[1], "['1:48']");
    assert!(
        first[6].contains("\"center\":40")
            && first[6].contains("\"left\":22")
            && first[6].contains("\"center\":32")
    );
    assert!(first[7].contains("\"right\":34"));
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
    let only = Theme {
        icons: true,
        app_px: 56,
        layout: false,
        paint: false,
        behavior: false,
        system: false,
        ..Default::default()
    };
    apply(&panel, &only)?;
    let large = read()?;
    for i in [0, 2, 3, 4, 5, 7] {
        assert_eq!(large[i], start[i]);
    }
    assert_eq!(large[1], "['1:64']");
    assert!(large[6].contains("\"center\":56"));
    apply(&panel, &Theme { app_px: 24, ..only })?;
    assert_eq!(read()?[1], large[1]);
    restore("awal.json")?;
    assert_eq!(read()?, start);
    let glass = Theme {
        glass: true,
        paint: true,
        layout: false,
        icons: false,
        opacity: 48,
        ..Default::default()
    };
    apply(&panel, &glass)?;
    let updated = read()?;
    for i in [0, 1, 2, 3, 4, 6, 7] {
        assert_eq!(updated[i], start[i]);
    }
    let file = root
        .join(".themes")
        .join(updated[5].trim_matches(39 as char))
        .join("cinnamon/cinnamon.css");
    assert!(fs::read_to_string(file)?.contains("background-blur: 8px"));
    restore("terakhir.json")?;
    assert_eq!(read()?, start);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn glass_opacity() {
    for opacity in [0, 48, 100] {
        let t = Theme {
            glass: true,
            opacity,
            blur: 12,
            shine: 40,
            ..Default::default()
        };
        let css = style(&t);
        assert!(css.contains("background-gradient-direction: vertical"));
        assert!(css.contains("background-blur: 12px"));
        assert_eq!(
            css.matches(&format!(",{:.2})", opacity as f32 / 100.))
                .count(),
            3
        );
        assert_ne!(t.highlight(), t.bg);
        let copy: Theme = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(style(&copy), css);
    }
    assert!(style(&Theme::default()).contains("background-blur: 0px"));
}
