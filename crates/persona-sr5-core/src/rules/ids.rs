use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Ids that can't be taken for those of another kind. They read as text, but text is none of them
/// until it is made one.
macro_rules! ids {
    ($($id:ident,)*) => {$(
        #[derive(
            Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
        )]
        #[serde(transparent)]
        pub struct $id(Cow<'static, str>);

        impl $id {
            pub const fn new(id: &'static str) -> Self {
                Self(Cow::Borrowed(id))
            }
        }

        impl From<&str> for $id {
            fn from(id: &str) -> Self {
                id.to_owned().into()
            }
        }

        impl From<String> for $id {
            fn from(id: String) -> Self {
                Self(id.into())
            }
        }

        impl Deref for $id {
            type Target = str;

            fn deref(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<str> for $id {
            fn as_ref(&self) -> &str {
                self
            }
        }

        impl fmt::Display for $id {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(self)
            }
        }
    )*};
}

ids! {
    QualityId,
    SkillId,
}
