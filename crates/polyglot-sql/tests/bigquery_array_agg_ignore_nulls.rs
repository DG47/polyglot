//! IGNORE NULLS and RESPECT NULLS inside ARRAY_AGG belong to ARRAY_AGG, also when
//! its argument is a function call such as NULLIF or CONCAT.
use polyglot_sql::DialectType;

fn transpile(sql: &str, source: DialectType, target: DialectType) -> String {
    polyglot_sql::transpile(sql, source, target)
        .unwrap()
        .remove(0)
}

#[test]
fn null_handling_stays_on_array_agg() {
    for sql in [
        "SELECT ARRAY_AGG(NULLIF(c.a, '') IGNORE NULLS) FROM t AS c",
        "SELECT ARRAY_AGG(CONCAT(c.a, 'x') IGNORE NULLS) FROM t AS c",
        "SELECT ARRAY_AGG(NULLIF(c.a, '') RESPECT NULLS) FROM t AS c",
        "SELECT ARRAY_AGG(NULLIF(c.a, '') IGNORE NULLS ORDER BY c.b LIMIT 2) FROM t AS c",
    ] {
        assert_eq!(
            transpile(sql, DialectType::BigQuery, DialectType::BigQuery),
            sql
        );
    }
}
