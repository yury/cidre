mod advertise_descriptor;
pub use advertise_descriptor::AdvertiseDesc;

mod object;
pub use object::Obj;

mod browse_descriptor;
pub use browse_descriptor::BrowseDesc;

mod browse_result;
pub use browse_result::BrowseResult;
pub use browse_result::Change as BrowseResultChange;
pub use browse_result::EnumerateIface as BrowserResultEnumerateIface;

mod browser;
pub use browser::BrowseResultsChandedHandler as BrowserBrowseResultsChandedHandler;
pub use browser::Browser;
pub use browser::State as BrowserState;
pub use browser::StateChangedHandler as BrowserChangedHandler;

pub mod connection;
pub use connection::Connection;
pub use connection::State as ConnectionState;
#[cfg(feature = "blocks")]
pub use connection::send_completion as connection_send_completion;

pub mod connection_group;
pub use connection_group::ConnectionGroup;
#[cfg(feature = "blocks")]
pub use connection_group::ConnectionGroupNewConnectionHandler;

pub mod content_context;
pub use content_context::ContentCtx;

pub mod ip_options;
pub use ip_options::IpVersion;

pub mod tcp_options;

pub mod tls_options;
pub use tls_options::SecProtocolOpts;
pub use tls_options::TlsCiphersuite;
pub use tls_options::TlsProtocolVersion;

pub mod quic_options;

mod txt_record;
pub use txt_record::TxtRecord;
#[cfg(feature = "blocks")]
pub use txt_record::TxtRecordAccessKey;
#[cfg(feature = "blocks")]
pub use txt_record::TxtRecordApplier;
pub use txt_record::TxtRecordFindKey;

pub mod udp_options;

mod endpoint;
pub use endpoint::Endpoint;
pub use endpoint::EndpointType;

mod error;
pub use error::Error;
pub use error::ErrorDomain;

pub mod group_descriptor;
pub use group_descriptor::EnumerateEndpointsBlock;
pub use group_descriptor::GroupDesc;
pub use group_descriptor::MulticastGroupDesc;

mod interface;
pub use interface::Iface;
pub use interface::IfaceRadioType;
pub use interface::IfaceType;

mod listener;
pub use listener::AdvertisedEndpointChangedHandler as ListenerAdvertisedEndpointChangedHandler;
pub use listener::Listener;
pub use listener::NewConnectionGroupHandler as ListenerNewConnectionGroupHandler;
pub use listener::NewConnectionHandler as ListenerNewConnectionHandler;
pub use listener::State as ListenerState;
pub use listener::StateChangedHandler as ListenerStateChangedHandler;

mod parameters;
#[cfg(feature = "blocks")]
pub use parameters::IterIfaceBlock;
#[cfg(feature = "blocks")]
pub use parameters::IterIfaceTypeBlock;
pub use parameters::MultipathService;
pub use parameters::Params;
pub use parameters::ParamsCfgProtocolBlock;
pub use parameters::ProtocolStack;
pub use parameters::ServiceClass;

mod path;
pub use path::EnumerateIfaces as PathEnumerateIfaces;
pub use path::Path;
pub use path::Status as PathStatus;
pub use path::UnsatisfiedReason as PathUnsatisfiedReason;

pub mod path_monitor;
pub use path_monitor::PathMonitor;

mod protocol_options;
pub use protocol_options::ProtocolDefinition;
pub use protocol_options::ProtocolMetadata;
pub use protocol_options::ProtocolOpts;

mod privacy_context;
pub use privacy_context::PrivacyContext;

mod resolver_config;
pub use resolver_config::ResolverCfg;

mod proxy_config;
pub use proxy_config::ProxyCfg;
pub use proxy_config::RelayHop;

#[link(name = "Network", kind = "framework")]
unsafe extern "C" {}
