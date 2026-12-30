use super::{Cause, cause, read};

#[test]
fn the_common_refusals_are_told_apart() {
    for (said, expected) in [
        (
            "553 5.7.1 Sender address rejected: not owned by you",
            Cause::Sender,
        ),
        (
            "550 5.7.60 SMTP; Client does not have permissions to send as this sender",
            Cause::Sender,
        ),
        (
            "550 5.1.1 <lena@example.com>: Recipient address rejected: User unknown",
            Cause::Unknown,
        ),
        (
            "550 Requested action not taken: mailbox unavailable",
            Cause::Unknown,
        ),
        (
            "550 5.4.1 Recipient address rejected: Access denied",
            Cause::Unknown,
        ),
        (
            "552 5.2.2 The email account that you tried to reach is over quota",
            Cause::Full,
        ),
        ("452 4.2.2 Mailbox full", Cause::Full),
        ("552 5.3.4 Message size exceeds fixed limit", Cause::Large),
        ("552 Message too large", Cause::Large),
        (
            "the message is larger than the other server accepts",
            Cause::Large,
        ),
        ("550 5.4.5 Daily user sending limit exceeded", Cause::Many),
        ("450 4.7.1 Error: too much mail from you", Cause::Many),
        (
            "421 4.7.28 Our system has detected an unusual rate of mail",
            Cause::Many,
        ),
        (
            "554 5.7.1 Message rejected as spam by Content Filtering",
            Cause::Spam,
        ),
        (
            "550 5.7.1 Service unavailable; client host blocked using a blocklist",
            Cause::Spam,
        ),
        ("530 5.7.0 Authentication required", Cause::Password),
        (
            "535 5.7.8 Username and Password not accepted",
            Cause::Password,
        ),
        ("the domain could not be found", Cause::NoDomain),
        ("the domain does not accept mail", Cause::NoDomain),
        ("the other server did not answer in time", Cause::Unreached),
        ("550 5.0.0 No", Cause::Other),
        ("550 5.ü.0", Cause::Other),
        ("554 Transaction failed", Cause::Other),
    ] {
        assert_eq!(cause(said), expected, "{said}");
    }
}

#[test]
fn an_address_before_the_answer_is_named() {
    let found = read("lena@example.com: 550 5.1.1 User unknown");
    assert_eq!(found.who, Some("lena@example.com"));
    assert_eq!(
        (found.cause, found.said),
        (Cause::Unknown, "550 5.1.1 User unknown")
    );
    let found = read("553 5.7.1 a@example.com: not owned");
    assert_eq!(found.who, None);
}
