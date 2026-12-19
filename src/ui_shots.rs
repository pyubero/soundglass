// Headless renders of the UI (egui_kittest + wgpu, no window) for checking layout by eye; panics on a glyph the fonts lack.
// SG_SHOTS=$PWD/target/shots/png SG_FILE=<an album MP3> XDG_DATA_HOME=$PWD/target/shots/data DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent cargo test --release -- --ignored ui_shots
use super::*;
use egui_kittest::{Harness, kittest::Queryable};
use std::path::Path;

fn app(cc: &eframe::CreationContext, path: PathBuf) -> App {
    let ctx: Arc<OnceLock<egui::Context>> = Arc::new(OnceLock::new());
    let _ = ctx.set(cc.egui_ctx.clone());
    let track = Track::load(path.clone(), repaint(&ctx));
    let files = folder::list_folder(&path);
    let index = files.iter().position(|p| *p == path).unwrap_or(0);
    cc.egui_ctx.set_fonts(fonts(None));
    let settings = settings::Settings::default();
    let theme_error = theme::apply(&cc.egui_ctx, &settings.theme);
    settings::apply_font_size(&cc.egui_ctx, settings.font_size);
    let (watched, changes) = folder::watch(repaint(&ctx), Duration::from_secs(1));
    let (show_info, show_edit, show_folder) = (false, false, false);
    let (window_size, info_width, edit_height, folder_width) = (None, settings.info_width, settings.edit_height, settings.folder_width);
    let (recent, volume, default_check, timings, t0) = (Vec::new(), settings.volume, None, false, Instant::now());
    let player: Result<Player, String> = Err("no sound device in the test".into());
    App { track, next: None, files, index, shuffle: (random_seed(), index), advanced: 0, ctx, cover: None, visual: visual::Visual::new(), settings, volume, speed: wsola::Speed::NORMAL, titled: None, recent, custom_speed: None, custom_fx: None, show_settings: false, show_info, show_edit, edit_height, edit_view: EditView::default(), show_spectrum: false, show_spectrum_settings: false, spectrum_view: EditView::default(), spectrum: spectrum::Spectrogram::new(), history: None, looping: false, sent_region: None, metronome: false, click_volume: 0.7, sent_clicks: None, beats_seen: 0, strip_cache: WaveCache::default(), panel_cache: WaveCache::default(), pending: None, show_save: false, save_job: None, save_notice: None, save_choice: save::Choice::default(), tag_editor: None, tag_job: None, cover_checked: 0, cover_found: None, cover_offer: None, cover_asked: Default::default(), rename: None, rename_file: None, delete_prompt: false, deleted: Vec::new(), watched, changes, own_stamp: None, changed_prompt: false, default_check, default_prompt: None, default_result: None, show_shortcuts: false, recording: None, shortcut_error: None, identify: None, identify_album: None, contribute: None, controls_height: 260.0, info_width, show_folder, folder_width, browse: None, window_size, theme_error, ai: ai::Ai::default(), file_clipboard: None, media_keys: media_keys::start(cc.egui_ctx.clone()), player, t0, timings, shown: false }
}

fn settle(h: &mut Harness<App>) {
    for _ in 0..200 {
        h.step();
        if h.state().track.done() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    for _ in 0..5 {
        h.step();
    }
}

fn shot(h: &mut Harness<App>, dir: &Path, name: &str) {
    settle(h);
    let img = h.render().expect("render");
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
#[ignore]
fn ui_shots() {
    let dir = PathBuf::from(std::env::var("SG_SHOTS").expect("SG_SHOTS"));
    let file = PathBuf::from(std::env::var("SG_FILE").expect("SG_FILE"));
    std::fs::create_dir_all(&dir).unwrap();
    let f = file.clone();
    let mut h = Harness::builder().with_size(settings::Settings::default().default_size).wgpu().build_eframe(move |cc| app(cc, f.clone()));
    shot(&mut h, &dir, "01-main");
    h.state_mut().settings.show_waveform = true;
    shot(&mut h, &dir, "02-main-waveform");
    for (i, menu) in ["File", "Track", "Edit", "Effects", "Local AI", "View"].iter().enumerate() {
        h.get_by_label(menu).click();
        shot(&mut h, &dir, &format!("03-menu-{i}-{}", menu.replace(' ', "")));
        h.key_press(egui::Key::Escape);
        h.step();
    }
    h.set_size(egui::vec2(1400.0, 860.0));
    {
        let a = h.state_mut();
        a.settings.practice = true;
        (a.show_info, a.show_edit, a.show_folder) = (true, true, true);
    }
    shot(&mut h, &dir, "04-all-panels");
    h.get_by_label("Practice").click();
    shot(&mut h, &dir, "05-menu-practice");
    h.key_press(egui::Key::Escape);
    let read = tags::read(&file).unwrap();
    let scenes: Vec<(&str, Box<dyn Fn(&mut App, bool)>)> = vec![
        ("06-settings", Box::new(|a, on| a.show_settings = on)),
        ("07-shortcuts", Box::new(|a, on| a.show_shortcuts = on)),
        ("08-save-as", Box::new(|a, on| a.show_save = on)),
        ("09-rename-file", Box::new(|a, on| a.rename_file = on.then(|| ("01 - St. Louis Blues.mp3".into(), false, None)))),
        ("10-rename-from-tags", Box::new(move |a, on| a.rename = on.then(|| ("{artist} - {title}".into(), Ok(tags::read(&a.track.path).unwrap()))))),
        ("11-delete", Box::new(|a, on| a.delete_prompt = on)),
        ("12-ai-models", Box::new(|a, on| a.ai.show_models = on)),
        ("13-custom-speed", Box::new(|a, on| a.custom_speed = on.then_some((Knob::Tempo, 1.0)))),
        ("14-custom-gain", Box::new(|a, on| a.custom_fx = on.then_some((Fx::Gain(3.0), 3.0)))),
        ("15-tag-editor", Box::new(move |a, on| a.tag_editor = on.then(|| TagEditor { read: read.clone(), draft: read.clone(), confirm: false, error: None }))),
    ];
    for (name, set) in &scenes {
        set(h.state_mut(), true);
        shot(&mut h, &dir, name);
        set(h.state_mut(), false);
        h.step();
    }
}
