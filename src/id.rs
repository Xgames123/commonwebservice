/// A macro to generate a wrapper type for ids.
/// The macro will automatically implement: [`serde::Deserialize`], [`serde::Serialize`], [`sqlx::Type`], [`Debug`], [`Clone`], [`Copy`], [`PartialEq`], [`Eq`], [`Hash`]
///
/// NOTE: This macro should be used as the re exported [`crate::id::id!`] instead of [`crate::id_impl!`]
///
/// # Create an id type backed by an i32
/// ```rust
/// id!(
///     /// Doc comments work
///     #[derive(Ord)] // Extra derives work (other attributes don't work)
///     pub number_id MyId(i32)
/// );
///
/// ```
/// # Create an id type backed by another type.
/// Note: Clone and Copy will need to be implemented manually
/// ```rust
/// id!(
///     /// Doc comments work
///     #[derive(Ord)] // Extra derives work and attributes work
///     pub id MyId(Uuid)
/// );
/// ```
#[macro_export]
macro_rules! id_impl {
    ($(#[$attr:meta])* $vis:vis id $name:ident($backing_type:ty)) => {
        $(#[$attr])*
        #[derive(serde::Deserialize, serde::Serialize, PartialEq, Eq, Hash, Debug)]
        #[serde(transparent)]
        $vis struct $name($backing_type);
        impl Into<$backing_type> for $name {
            fn into(self) -> $backing_type {
                self.0
            }
        }
        impl std::ops::Deref for $name {
            type Target = $backing_type;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl From<$backing_type> for $name {
            fn from(value: $backing_type) -> Self {
                Self(value)
            }
        }

    };

}
pub use id_impl as id;

#[cfg(feature = "uuid_id")]
#[macro_export]
macro_rules! uuid_id_impl {
    ($(#[$attr:meta])* $vis:vis uuid $name:ident) => {
        $crate::id::id!($(#[$attr])* #[derive(Clone, Copy)] $vis id $name(uuid::Uuid));
    }
}
#[cfg(feature = "uuid_id")]
pub use uuid_id_impl as uuid_id;
