//! `zk_budget_holds`: the production queries and the two out-of-domain points open at
//! most `2·N` points of a mask; a folding arity of 8 opens more, unless the queries fall.

use orbinum_air::config::{rows_for_zk, zk_budget_holds, FriSettings, EXT_DEGREE, PARAMS};

#[test]
fn the_production_queries_stay_within_the_zk_budget() {
    assert!(zk_budget_holds(&PARAMS));
    let openings = (1 << PARAMS.max_log_arity) * PARAMS.num_queries + 2 * EXT_DEGREE;
    assert!(openings <= 2 * rows_for_zk(PARAMS.num_queries));
}

#[test]
fn a_wider_folding_arity_breaks_the_zk_budget() {
    let arity_8 = FriSettings {
        max_log_arity: 3,
        ..PARAMS
    };
    assert!(!zk_budget_holds(&arity_8));
    let fewer_queries = FriSettings {
        num_queries: 30,
        ..arity_8
    };
    assert!(zk_budget_holds(&fewer_queries));
    let one_more = FriSettings {
        num_queries: 31,
        ..arity_8
    };
    assert!(!zk_budget_holds(&one_more));
}
