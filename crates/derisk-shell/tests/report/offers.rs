//! What the shell and its palette offer to report.

use derisk_actions::{
    action::{Action, Effect},
    report::Problem,
};
use derisk_geom::geom::rect;
use derisk_shell::{
    palette,
    shell::{Error, Shell},
};

fn shell() -> Shell {
    Shell::new(rect(0, 0, 1920, 1080), false)
}

#[test]
fn a_failed_unit_is_reported_only_while_it_is_failed() {
    let mut shell = shell();
    let report = |unit: &str| Action::ReportUnit { unit: unit.into() };
    assert!(matches!(
        shell.apply(report("foo.service")),
        Err(Error::UnknownUnit(_))
    ));
    shell.failed_units = vec!["foo.service".into()];
    assert_eq!(
        shell.apply(report("foo.service")).unwrap(),
        vec![Effect::Report {
            problem: Problem::Failed {
                unit: "foo.service".into(),
                user: true,
            },
            window: None,
        }]
    );
}

#[test]
fn a_window_is_reported_with_its_app_and_left_for_the_host_to_fill_in() {
    let mut shell = shell();
    let (window, _) = shell.map_window("org.example.Viewer", "secret plans.odt");
    let effects = shell
        .apply(Action::ReportWindow {
            window: Some(window.get()),
        })
        .unwrap();
    // The title, the person's document, is not in it.
    assert_eq!(
        effects,
        vec![Effect::Report {
            problem: Problem::NotResponding {
                app: "org.example.Viewer".into(),
                pid: None,
                seconds: 0,
            },
            window: Some(window.get()),
        }]
    );
}

#[test]
fn the_palette_offers_to_report_a_failed_service_only_where_reports_go() {
    let mut shell = shell();
    shell.failed_units = vec!["foo.service".into()];
    let titles = |shell: &Shell| -> Vec<String> {
        palette::entries(shell, &[], &[])
            .into_iter()
            .filter(|e| e.title.ends_with(" foo.service"))
            .map(|e| e.title)
            .collect()
    };
    assert_eq!(
        titles(&shell),
        ["Restart foo.service", "Dismiss foo.service"]
    );
    shell.can.report = true;
    assert_eq!(
        titles(&shell),
        [
            "Restart foo.service",
            "Dismiss foo.service",
            "Report foo.service"
        ]
    );
    let report = palette::entries(&shell, &[], &[])
        .into_iter()
        .find(|e| e.title == "Report foo.service")
        .unwrap();
    assert!(report.reports());
    assert_eq!(
        report.actions,
        [Action::ReportUnit {
            unit: "foo.service".into()
        }]
    );
}
