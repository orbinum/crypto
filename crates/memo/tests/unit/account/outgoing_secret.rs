//! `outgoing_secret` is the root's outgoing secret: one per account and handshake index.

use orbinum_memo::account;

use crate::support::root;

#[test]
fn it_is_the_roots_outgoing_secret_of_each_index() {
    let r = root(1);
    assert_eq!(account::outgoing_secret(&r, 0, 3), r.outgoing_secret(0, 3));
    assert_ne!(
        account::outgoing_secret(&r, 0, 3),
        account::outgoing_secret(&r, 0, 4)
    );
    assert_ne!(
        account::outgoing_secret(&r, 0, 3),
        account::outgoing_secret(&r, 1, 3)
    );
    assert_ne!(
        account::outgoing_secret(&r, 0, 3),
        account::outgoing_secret(&root(2), 0, 3)
    );
}
