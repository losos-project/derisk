use super::*;

/// What `lpstat -o` prints.
fn stat() -> &'static str {
    "Net-ada-1               ada               1024   Fri 01 Jan 2027 09:23:02\n\
                    Net-ada-12              unknown           1024   Fri 01 Jan 2027 09:23:11\n"
}

/// What `lpq -a -l` prints.
fn lpq() -> &'static str {
    "\n\nada: active                            [job 1 localhost]\n        \
                   Minutes of the meeting                  1024 bytes\n\
                   \n\nunknown: 1st                               [job 12 localhost]\n        \
                   unknown                                 1024 bytes\n"
}

#[test]
fn a_job_has_the_title_lpq_gives_it() {
    let jobs = Job::read(stat(), lpq());
    assert_eq!(jobs.len(), 2);
    assert_eq!(jobs[0].id, "Net-ada-1");
    let document = jobs[0].known.as_ref().unwrap();
    assert_eq!(
        (&*document.title, &*document.owner),
        ("Minutes of the meeting", "ada")
    );
    assert!(jobs[0].is_for("Net-ada") && !jobs[0].is_for("Net"));
    assert_eq!(jobs[1].number(), "12");
}

#[test]
fn a_job_of_somebody_else_stays_theirs() {
    assert_eq!(Job::read(stat(), lpq())[1].known, None);
}

#[test]
fn a_job_lpq_does_not_name_goes_by_its_number() {
    let jobs = Job::read(stat(), "no entries\n");
    assert_eq!(jobs[0].known.as_ref().unwrap().title, "Net-ada-1");
    assert_eq!(Job::read("", ""), Vec::new());
}
