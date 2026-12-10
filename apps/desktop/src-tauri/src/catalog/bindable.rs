/// Types the catalog can describe to the webview; with the `ts` feature they must have bindings.
#[cfg(feature = "ts")]
pub trait Bindable: ts_rs::TS + 'static {}
#[cfg(feature = "ts")]
impl<T: ts_rs::TS + 'static> Bindable for T {}

#[cfg(not(feature = "ts"))]
pub trait Bindable {}
#[cfg(not(feature = "ts"))]
impl<T> Bindable for T {}
