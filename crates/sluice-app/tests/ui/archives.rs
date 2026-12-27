//! Unpacking and packing on the server: what is asked first, the strip while it runs and
//! what happens when it ends.

use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};
use sluice_core::Refusal;
use sluice_remote::ArchiveFailure;

use crate::common::{self, App, World, archives::Holds};

const WEB: (&str, usize) = ("server", 0);
const UNPACK: &str = "Entpacken …";
const PACK: &str = "Packen …";
const CONFIRM: &str = "dialog-confirm";
const STRIP: &str = "job-strip";
/// The folder `assets` and `index.html` come before the archive. A new folder moves it
/// down by one.
const SHOP: usize = 2;

fn world() -> World {
    let world = World::new();
    world.seed_linked_server();
    world.seed_known_key(common::FINGERPRINT);
    world.server().add_file("/srv/shop.tar.gz");
    world
}

fn connected<'a>(world: &World, cx: &'a mut TestAppContext) -> App<'a> {
    let mut app = world.start(cx);
    app.click(WEB);
    app
}

fn pick(app: &mut App<'_>, row: usize, entry: &str) {
    app.click(("remote-files", row));
    app.right_click(("remote-files", row));
    app.choose(entry);
    app.wait();
}

fn label(app: &mut App<'_>, id: impl Into<ElementId>) -> String {
    let id = id.into();
    app.cx
        .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

fn title(app: &mut App<'_>) -> String {
    label(app, "dialog-title")
}

#[gpui_kit::test]
fn unpacking_twice_gives_shop_and_shop_2(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let archives = &world.server().archives;

    for (job, folder) in [(0, "shop"), (1, "shop (2)")] {
        pick(&mut app, SHOP + job, UNPACK);
        assert_eq!(title(&mut app), "shop.tar.gz entpacken");
        app.click(CONFIRM);
        assert_eq!(archives.unpacked(job).target, folder);
        assert_eq!(archives.unpacked(job).only_folder.as_deref(), Some("shop"));
        assert_eq!(label(&mut app, STRIP), "shop.tar.gz wird entpackt");

        archives.progress(job, 1, 3);
        app.wait();
        world.server().finish_job(job);
        app.wait();
        assert!(!app.has(STRIP));
        assert_eq!(label(&mut app, "said"), format!("{folder} ist fertig."));
    }
    assert!(world.server().node("/srv/shop (2)").is_some());
}

#[gpui_kit::test]
fn a_refused_archive_changes_nothing(cx: &mut TestAppContext) {
    let world = world();
    let archives = &world.server().archives;
    let refusal = Refusal::Outside("../../etc/cron.d/x".into());
    archives.holds("shop.tar.gz", Holds::Refused(refusal));
    let mut app = connected(&world, cx);
    let before = world.server().all_nodes().len();

    pick(&mut app, SHOP, UNPACK);
    assert_eq!(title(&mut app), "shop.tar.gz wird nicht entpackt");
    app.click(CONFIRM);

    assert!(!app.has("dialog-title"));
    assert_eq!(archives.count(), 0);
    assert_eq!(world.server().all_nodes().len(), before);
}

#[gpui_kit::test]
fn a_link_found_while_unpacking_is_told_in_a_dialog(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    pick(&mut app, SHOP, UNPACK);
    app.click(CONFIRM);

    let refusal = Refusal::LinkOutside {
        link: "uploads".into(),
        target: "/etc".into(),
    };
    world
        .server()
        .archives
        .fail(0, ArchiveFailure::Refused(refusal));
    app.wait();

    assert_eq!(title(&mut app), "shop.tar.gz wird nicht entpackt");
    assert!(!app.has(STRIP));
}

#[gpui_kit::test]
fn a_job_is_stopped_and_only_one_runs_at_a_time(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let archives = &world.server().archives;
    pick(&mut app, SHOP, UNPACK);
    app.click(CONFIRM);

    pick(&mut app, SHOP, PACK);
    assert!(!app.has("dialog-title"));
    assert_eq!(
        label(&mut app, "said"),
        "Erst wenn „shop.tar.gz wird entpackt“ fertig ist."
    );

    app.click("job-cancel");
    assert!(archives.asked_to_stop(0));
    assert!(app.has(STRIP), "it stays until it has cleared up");
    archives.stopped(0);
    app.wait();
    assert!(!app.has(STRIP));
    assert!(label(&mut app, "said").starts_with("Abgebrochen."));
}

#[gpui_kit::test]
fn closing_the_tab_asks_and_ends_the_job(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let archives = &world.server().archives;
    pick(&mut app, SHOP, UNPACK);
    app.click(CONFIRM);

    app.press("ctrl-w");
    assert_eq!(label(&mut app, "dialog-confirm"), "Abbrechen und schließen");
    app.click("dialog-cancel");
    assert!(!archives.asked_to_stop(0), "the job goes on");

    app.press("ctrl-w");
    app.click(CONFIRM);
    assert!(archives.asked_to_stop(0));
}

#[gpui_kit::test]
fn packing_takes_a_free_name_and_the_chosen_kind(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let archives = &world.server().archives;

    // The name of "shop.tar.gz" without its ending, with it again: it is taken.
    pick(&mut app, SHOP, PACK);
    assert_eq!(title(&mut app), "shop.tar.gz packen");
    app.click(CONFIRM);
    assert_eq!(archives.count(), 0, "the name is taken");

    app.click(("pack-kind", 1_usize));
    app.click("pack-ignored");
    app.click(CONFIRM);
    let job = archives.packed(0);
    assert_eq!(job.target, "shop.zip");
    assert_eq!(job.names, ["shop.tar.gz"]);
    assert!(job.left_out.matches(".git"));
    assert_eq!(label(&mut app, STRIP), "shop.zip wird gepackt");

    world.server().finish_job(0);
    app.wait();
    assert_eq!(label(&mut app, "said"), "shop.zip ist fertig.");
    assert!(world.server().node("/srv/shop.zip").is_some());
}

#[gpui_kit::test]
fn without_zip_the_same_is_offered_as_tar(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let archives = &world.server().archives;
    pick(&mut app, 0, PACK);
    app.click(("pack-kind", 1_usize));
    app.click(CONFIRM);

    archives.fail(0, ArchiveFailure::Missing("zip".into()));
    app.wait();
    assert_eq!(title(&mut app), "assets packen");
    app.click(CONFIRM);
    app.click(CONFIRM);

    assert_eq!(archives.packed(1).target, "assets.tar.gz");
    assert_eq!(archives.packed(1).names, ["assets"]);
}

#[gpui_kit::test]
fn quitting_asks_and_waits_until_the_job_has_cleared_up(cx: &mut TestAppContext) {
    let world = world();
    let mut app = connected(&world, cx);
    let archives = &world.server().archives;
    pick(&mut app, SHOP, UNPACK);
    app.click(CONFIRM);

    assert!(!app.cx.simulate_close());
    app.settle();
    assert_eq!(label(&mut app, "dialog-confirm"), "Abbrechen und beenden");
    app.click(CONFIRM);

    assert!(archives.asked_to_stop(0));
    assert!(!app.cx.simulate_close(), "it is still clearing up");
    archives.stopped(0);
    app.wait();
}

#[gpui_kit::test]
fn an_ftp_server_offers_neither(cx: &mut TestAppContext) {
    let world = world();
    let servers = world.saved("servers.json");
    world.seed(
        "servers.json",
        &servers.replace(r#""user":"deploy""#, r#""user":"deploy","protocol":"ftp""#),
    );
    let mut app = connected(&world, cx);

    app.click(("remote-files", SHOP));
    app.right_click(("remote-files", SHOP));
    let offered = app.cx.update(|window, _| {
        let menu = window.within("popup-menu");
        let found = |label| menu.try_find_by_label(label).is_some();
        (found(UNPACK), found(PACK))
    });
    assert_eq!(offered, (false, false));
}

#[gpui_kit::test]
fn too_little_room_is_warned_about_before_the_start(cx: &mut TestAppContext) {
    let world = world();
    let holds = Holds::Shop { free: 8_000 };
    world.server().archives.holds("shop.tar.gz", holds);
    let mut app = connected(&world, cx);

    pick(&mut app, SHOP, UNPACK);

    assert_eq!(label(&mut app, CONFIRM), "Trotzdem entpacken");
    assert_eq!(world.server().archives.count(), 0);
}
