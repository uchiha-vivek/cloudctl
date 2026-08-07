//! Scope types describing *where* a provider should look for resources.

/// Identifies the subscription/account and, optionally, the narrower
/// resource-group-equivalent scope a discovery run should be limited to.
///
/// `resource_group` is `None` for subscription-wide inventory scans and
/// `Some(..)` for a targeted `cloudctl snapshot <resource-group>` run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryScope {
    /// Cloud subscription, account, or project identifier.
    pub subscription_id: String,
    /// Optional narrower scope (e.g. an Azure resource group).
    pub resource_group: Option<String>,
}

impl DiscoveryScope {
    /// Scope a discovery run to a specific resource group.
    pub fn resource_group(
        subscription_id: impl Into<String>,
        resource_group: impl Into<String>,
    ) -> Self {
        Self {
            subscription_id: subscription_id.into(),
            resource_group: Some(resource_group.into()),
        }
    }

    /// Scope a discovery run to an entire subscription.
    pub fn subscription(subscription_id: impl Into<String>) -> Self {
        Self {
            subscription_id: subscription_id.into(),
            resource_group: None,
        }
    }
}
