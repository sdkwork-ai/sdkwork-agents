//! Remote transport device authority for SDKWork agents.
//!
//! A DSH tunnel between this application's client and a Host authenticates with a
//! *device* identity and its access/refresh token pair. That pair is deliberately
//! independent of the user's sign-in session: the Relay only ever validates the
//! device access token, and no tunnel call re-checks a user session.
//!
//! Applications therefore must not run a second user login next to SDKWork IAM.
//! Instead the client presents an authenticated IAM session once, and this crate
//! issues the device credentials for it (see [`bridge`]). Afterwards the tunnel
//! runs on [`DeviceRegistry::authenticate`] alone.
//!
//! Layers:
//! * [`device`] — the identity/token wire shapes both sides agree on.
//! * [`registry`] — device registration, token rotation, revocation, the
//!   authority that decides whether a presented token is still good.
//! * [`bridge`] — turning a verified IAM session into device credentials.
//!
//! Only token *digests* are retained; a copy of the registry state cannot be
//! replayed to authenticate.

pub mod bridge;
pub mod device;
pub mod registry;

pub use bridge::{issue_device_for_session, SessionPrincipal};
pub use device::{DeviceDescriptor, DeviceRole, DeviceTokenPair, RemoteTransportError};
pub use registry::{DevicePrincipal, DeviceRegistry, RegistryLimits, SavedDevice};
