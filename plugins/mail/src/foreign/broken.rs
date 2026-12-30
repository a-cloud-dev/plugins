use io_imap::rfc3501::append_stream::ImapMessageAppendStreamError;
use io_imap::rfc3501::capability::ImapCapabilityGetError;
use io_imap::rfc3501::copy::ImapMessageCopyError;
use io_imap::rfc3501::create::ImapMailboxCreateError;
use io_imap::rfc3501::examine::ImapMailboxExamineError;
use io_imap::rfc3501::expunge::ImapMailboxExpungeError;
use io_imap::rfc3501::fetch::ImapMessageFetchError;
use io_imap::rfc3501::list::ImapMailboxListError;
use io_imap::rfc3501::search::ImapMessageSearchError;
use io_imap::rfc3501::select::ImapMailboxSelectError;
use io_imap::rfc3501::store::ImapMessageStoreError;
use io_imap::rfc4315::expunge_uid::ImapMessageExpungeUidError;
use io_imap::rfc6851::r#move::ImapMessageMoveError;
use io_imap::send::{ImapSendError, ImapStatusError};

const LONGEST_REASON: usize = 200;

#[derive(Debug, PartialEq, Eq)]
pub enum Broken {
    Refused(String),
    TooMuch,
    Odd,
    Late,
    Over,
    Gone,
}

impl From<ImapStatusError> for Broken {
    fn from(said: ImapStatusError) -> Self {
        let plain = said.text.chars().filter(|sign| !sign.is_control());
        Self::Refused(plain.take(LONGEST_REASON).collect())
    }
}

impl From<ImapSendError> for Broken {
    fn from(error: ImapSendError) -> Self {
        match error {
            ImapSendError::Eof => Self::Gone,
            ImapSendError::MessageTooLong(_) | ImapSendError::ResponseTooLong(_) => Self::TooMuch,
            _ => Self::Odd,
        }
    }
}

macro_rules! broken {
    ($($error:ident),*) => {$(
        impl From<$error> for Broken {
            fn from(error: $error) -> Self {
                match error {
                    $error::No(said) | $error::Bad(said) => said.into(),
                    $error::Bye(_) => Self::Gone,
                    $error::Send(error) => error.into(),
                    _ => Self::Odd,
                }
            }
        }
    )*};
}

broken!(
    ImapCapabilityGetError,
    ImapMailboxCreateError,
    ImapMailboxExpungeError,
    ImapMailboxSelectError,
    ImapMessageAppendStreamError,
    ImapMessageCopyError,
    ImapMessageExpungeUidError,
    ImapMessageMoveError,
    ImapMessageStoreError,
    ImapMailboxExamineError,
    ImapMailboxListError,
    ImapMessageFetchError,
    ImapMessageSearchError
);
