use serde_json::json;

use crate::{Answer, Ask, Standing};

#[test]
fn asks_are_what_the_docs_say() {
    let ask = serde_json::to_value(Ask::Pair("1f".into())).unwrap();
    assert_eq!(ask, json!({ "ask": "pair", "of": "1f" }));
    let ask = serde_json::to_value(Ask::Phones).unwrap();
    assert_eq!(ask, json!({ "ask": "phones" }));
}

#[test]
fn phones_are_what_the_docs_say() {
    let text = r#"{"on":true,"phones":[{"id":"1f","name":"iPhone","standing":{"asking":"1A2B3C4D"}},
                   {"id":"2f","name":"Tablet","standing":"connected"}]}"#;
    let answer: Answer = serde_json::from_str(text).unwrap();
    let phones = answer.phones();
    assert!(answer.on());
    assert_eq!(phones[0].standing(), &Standing::Asking("1A2B3C4D".into()));
    assert_eq!((phones[1].id(), phones[1].name()), ("2f", "Tablet"));
    assert!(phones[1].paired() && !phones[0].paired());
}
