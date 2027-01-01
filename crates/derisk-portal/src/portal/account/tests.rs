use super::Person;

#[test]
fn a_person_is_on_a_line_of_the_password_file() {
    let line = "ada:x:60100:60100:Ada Lovelace,,,:/home/ada:/bin/sh\n";
    let person = Person::read(line);
    assert_eq!((&*person.account, &*person.name), ("ada", "Ada Lovelace"));
    assert_eq!(Person::read(""), Person::default());
}
