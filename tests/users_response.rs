use std::sync::LazyLock;

use serde_test::{Token, assert_de_tokens, assert_tokens};

use narou::models::{UsersItem, UsersResults};

static USER_RESPONSE: LazyLock<UsersResults> = LazyLock::new(|| UsersResults {
    all_count: 12345,
    user_results: vec![
        UsersItem {
            user_id: Some(482910),
            name: Some(String::from("一さん")),
            yomikata: Some(String::from("イチサン")),
            first_character: Some(String::from("い")),
            novel_count: Some(23),
            review_count: Some(8),
            novel_length: Some(95),
            global_points: Some(67),
        },
        UsersItem {
            user_id: Some(729341),
            name: Some(String::from("二さん")),
            yomikata: Some(String::from("ニサン")),
            first_character: Some(String::from("に")),
            novel_count: Some(45),
            review_count: Some(12),
            novel_length: Some(78),
            global_points: Some(34),
        },
        UsersItem {
            user_id: Some(156782),
            name: Some(String::from("三さん")),
            yomikata: Some(String::from("サンサン")),
            first_character: Some(String::from("さ")),
            novel_count: Some(61),
            review_count: Some(29),
            novel_length: Some(50),
            global_points: Some(88),
        },
    ],
});

#[test]
fn users_results_tokens() {
    assert_tokens(
        &*USER_RESPONSE,
        &[
            Token::Seq { len: Some(4) },
            // allcount
            Token::Map { len: Some(1) },
            Token::Str("allcount"),
            Token::U64(12345),
            Token::MapEnd,
            // first user
            Token::Map { len: Some(8) },
            Token::Str("userid"),
            Token::U64(482910),
            Token::Str("name"),
            Token::Str("一さん"),
            Token::Str("yomikata"),
            Token::Str("イチサン"),
            Token::Str("name1st"),
            Token::Str("い"),
            Token::Str("novel_cnt"),
            Token::U64(23),
            Token::Str("review_cnt"),
            Token::U64(8),
            Token::Str("novel_length"),
            Token::U64(95),
            Token::Str("sum_global_point"),
            Token::U64(67),
            Token::MapEnd,
            // second user
            Token::Map { len: Some(8) },
            Token::Str("userid"),
            Token::U64(729341),
            Token::Str("name"),
            Token::Str("二さん"),
            Token::Str("yomikata"),
            Token::Str("ニサン"),
            Token::Str("name1st"),
            Token::Str("に"),
            Token::Str("novel_cnt"),
            Token::U64(45),
            Token::Str("review_cnt"),
            Token::U64(12),
            Token::Str("novel_length"),
            Token::U64(78),
            Token::Str("sum_global_point"),
            Token::U64(34),
            Token::MapEnd,
            // third user
            Token::Map { len: Some(8) },
            Token::Str("userid"),
            Token::U64(156782),
            Token::Str("name"),
            Token::Str("三さん"),
            Token::Str("yomikata"),
            Token::Str("サンサン"),
            Token::Str("name1st"),
            Token::Str("さ"),
            Token::Str("novel_cnt"),
            Token::U64(61),
            Token::Str("review_cnt"),
            Token::U64(29),
            Token::Str("novel_length"),
            Token::U64(50),
            Token::Str("sum_global_point"),
            Token::U64(88),
            Token::MapEnd,
            Token::SeqEnd,
        ],
    );
}

#[test]
fn users_api_json() {
    let json_response = r#"[
  {
    "allcount": 12345
  },
  {
    "userid": 482910,
    "name": "一さん",
    "yomikata": "イチサン",
    "name1st": "い",
    "novel_cnt": 23,
    "review_cnt": 8,
    "novel_length": 95,
    "sum_global_point": 67
  },
  {
    "userid": 729341,
    "name": "二さん",
    "yomikata": "ニサン",
    "name1st": "に",
    "novel_cnt": 45,
    "review_cnt": 12,
    "novel_length": 78,
    "sum_global_point": 34
  },
  {
    "userid": 156782,
    "name": "三さん",
    "yomikata": "サンサン",
    "name1st": "さ",
    "novel_cnt": 61,
    "review_cnt": 29,
    "novel_length": 50,
    "sum_global_point": 88
  }
]"#;

    let parsed: UsersResults = serde_json::from_str(json_response).unwrap();
    assert_eq!(&parsed, &*USER_RESPONSE);

    let text = serde_json::to_string_pretty(&*USER_RESPONSE).unwrap();
    assert_eq!(json_response, &text);
}

#[test]
fn users_api_json_round_trip() {
    assert_eq!(
        *USER_RESPONSE,
        serde_json::from_str::<UsersResults>(&serde_json::to_string(&*USER_RESPONSE).unwrap())
            .unwrap()
    )
}

#[test]
fn users_api_yaml_old() {
    let yaml_response_old = r#"---
- 
  allcount: 12345
- 
  userid: 482910
  name: 一さん
  yomikata: イチサン
  name1st: い
  novel_cnt: 23
  review_cnt: 8
  novel_length: 95
  sum_global_point: 67
- 
  userid: 729341
  name: 二さん
  yomikata: ニサン
  name1st: に
  novel_cnt: 45
  review_cnt: 12
  novel_length: 78
  sum_global_point: 34
- 
  userid: 156782
  name: 三さん
  yomikata: サンサン
  name1st: さ
  novel_cnt: 61
  review_cnt: 29
  novel_length: 50
  sum_global_point: 88
"#;

    let parsed: UsersResults = serde_saphyr::from_str(yaml_response_old).unwrap();
    assert_eq!(&parsed, &*USER_RESPONSE);
}

#[test]
fn users_api_yaml_new() {
    let yaml_response_new = r#"---
- allcount: 12345
- userid: 482910
  name: "\u4E00\u3055\u3093"
  yomikata: "\u30A4\u30C1\u30B5\u30F3"
  name1st: "\u3044"
  novel_cnt: 23
  review_cnt: 8
  novel_length: 95
  sum_global_point: 67
- userid: 729341
  name: "\u4E8C\u3055\u3093"
  yomikata: "\u30CB\u30B5\u30F3"
  name1st: "\u306B"
  novel_cnt: 45
  review_cnt: 12
  novel_length: 78
  sum_global_point: 34
- userid: 156782
  name: "\u4E09\u3055\u3093"
  yomikata: "\u30B5\u30F3\u30B5\u30F3"
  name1st: "\u3055"
  novel_cnt: 61
  review_cnt: 29
  novel_length: 50
  sum_global_point: 88
...
"#;

    let parsed: UsersResults = serde_saphyr::from_str(yaml_response_new).unwrap();
    assert_eq!(&parsed, &*USER_RESPONSE);
}

#[test]
fn users_api_yaml_round_trip() {
    assert_eq!(
        *USER_RESPONSE,
        serde_saphyr::from_str::<UsersResults>(&serde_saphyr::to_string(&*USER_RESPONSE).unwrap())
            .unwrap()
    )
}

#[test]
fn users_api_php() {
    let php_response = r#"a:4:{i:0;a:1:{s:8:"allcount";i:12345;}i:1;a:8:{s:6:"userid";i:482910;s:4:"name";s:9:"一さん";s:8:"yomikata";s:12:"イチサン";s:7:"name1st";s:3:"い";s:9:"novel_cnt";i:23;s:10:"review_cnt";i:8;s:12:"novel_length";i:95;s:16:"sum_global_point";i:67;}i:2;a:8:{s:6:"userid";i:729341;s:4:"name";s:9:"二さん";s:8:"yomikata";s:9:"ニサン";s:7:"name1st";s:3:"に";s:9:"novel_cnt";i:45;s:10:"review_cnt";i:12;s:12:"novel_length";i:78;s:16:"sum_global_point";i:34;}i:3;a:8:{s:6:"userid";i:156782;s:4:"name";s:9:"三さん";s:8:"yomikata";s:12:"サンサン";s:7:"name1st";s:3:"さ";s:9:"novel_cnt";i:61;s:10:"review_cnt";i:29;s:12:"novel_length";i:50;s:16:"sum_global_point";i:88;}}"#;

    let parsed: UsersResults = serde_php::from_bytes(php_response.as_bytes()).unwrap();
    assert_eq!(&parsed, &*USER_RESPONSE)
}

#[test]
fn users_api_php_round_trip() {
    assert_eq!(
        *USER_RESPONSE,
        serde_php::from_bytes::<UsersResults>(&serde_php::to_vec(&*USER_RESPONSE).unwrap())
            .unwrap()
    )
}

#[test]
fn users_api_ignores_extras() {
    assert_de_tokens(
        &UsersResults {
            all_count: 24367,
            user_results: vec![UsersItem {
                user_id: Some(482910),
                name: Some(String::from("一さん")),
                ..Default::default()
            }],
        },
        &[
            Token::Seq { len: Some(2) },
            // allcount
            Token::Map { len: Some(2) },
            Token::Str("allcount"),
            Token::U64(24367),
            Token::Str("junk"),
            Token::Bool(true),
            Token::MapEnd,
            // first user
            Token::Map { len: Some(3) },
            Token::Str("userid"),
            Token::U64(482910),
            Token::Str("name"),
            Token::Str("一さん"),
            Token::Str("random float"),
            Token::F32(1.7324),
            Token::MapEnd,
            Token::SeqEnd,
        ],
    );
}

#[test]
fn users_api_empty() {
    assert_de_tokens(
        &UsersResults {
            all_count: 0,
            user_results: vec![],
        },
        &[
            Token::Seq { len: Some(1) },
            // allcount
            Token::Map { len: Some(1) },
            Token::Str("allcount"),
            Token::U64(0),
            Token::MapEnd,
            Token::SeqEnd,
        ],
    );
}
