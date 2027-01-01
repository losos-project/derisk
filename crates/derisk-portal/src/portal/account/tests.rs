use super::{Account, Person};

#[test]
fn a_person_is_on_a_line_of_the_password_file() {
    let line = "ada:x:60100:60100:Ada Lovelace,,,:/home/ada:/bin/sh\n";
    let person = Person::read(line);
    assert_eq!((&*person.account, &*person.name), ("ada", "Ada Lovelace"));
    assert_eq!(Person::read(""), Person::default());
}

#[test]
fn an_app_without_a_name_is_not_named_in_the_middle_of_the_title() {
    assert_eq!(Account::title(""), "Tell an app who you are?");
    assert_eq!(Account::title("org.a.B"), "Tell org.a.B who you are?");
}
