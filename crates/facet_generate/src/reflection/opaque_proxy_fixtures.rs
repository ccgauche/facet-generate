use facet::Facet;

pub struct WithoutFacet(pub String);

pub struct WithoutFacetOption(pub Option<WithoutFacet>);

pub struct WithoutFacetList(pub Vec<WithoutFacet>);

pub struct WithoutFacetBox(pub Box<WithoutFacet>);

#[derive(Facet)]
pub struct UserId(pub String);

impl From<UserId> for WithoutFacet {
    fn from(value: UserId) -> Self {
        Self(value.0)
    }
}

impl From<WithoutFacet> for UserId {
    fn from(value: WithoutFacet) -> Self {
        Self(value.0)
    }
}

impl From<&WithoutFacet> for UserId {
    fn from(value: &WithoutFacet) -> Self {
        Self(value.0.clone())
    }
}

#[derive(Facet)]
pub struct OptionalUserId(pub Option<UserId>);

impl From<OptionalUserId> for WithoutFacetOption {
    fn from(value: OptionalUserId) -> Self {
        Self(value.0.map(|v| WithoutFacet(v.0)))
    }
}

impl From<&WithoutFacetOption> for OptionalUserId {
    fn from(value: &WithoutFacetOption) -> Self {
        Self(value.0.as_ref().map(|v| UserId(v.0.clone())))
    }
}

#[derive(Facet)]
pub struct UserIdList(pub Vec<UserId>);

impl From<UserIdList> for WithoutFacetList {
    fn from(value: UserIdList) -> Self {
        Self(value.0.into_iter().map(|v| WithoutFacet(v.0)).collect())
    }
}

impl From<&WithoutFacetList> for UserIdList {
    fn from(value: &WithoutFacetList) -> Self {
        Self(value.0.iter().map(|v| UserId(v.0.clone())).collect())
    }
}

#[derive(Facet)]
pub struct UserIdBox(pub Box<UserId>);

impl From<UserIdBox> for WithoutFacetBox {
    fn from(value: UserIdBox) -> Self {
        Self(Box::new(WithoutFacet(value.0.0)))
    }
}

impl From<&WithoutFacetBox> for UserIdBox {
    fn from(value: &WithoutFacetBox) -> Self {
        Self(Box::new(UserId(value.0.0.clone())))
    }
}

#[derive(Facet)]
pub struct OrgId(pub String);

impl From<OrgId> for WithoutFacet {
    fn from(value: OrgId) -> Self {
        Self(value.0)
    }
}

impl From<WithoutFacet> for OrgId {
    fn from(value: WithoutFacet) -> Self {
        Self(value.0)
    }
}

impl From<&WithoutFacet> for OrgId {
    fn from(value: &WithoutFacet) -> Self {
        Self(value.0.clone())
    }
}
