/// Serializes an error as its message, the text the webview shows.
macro_rules! serialize_as_message {
    ($error:ty) => {
        impl serde::Serialize for $error {
            fn serialize<S: serde::Serializer>(
                &self,
                serializer: S,
            ) -> std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.to_string())
            }
        }
    };
}

pub(crate) use serialize_as_message;
