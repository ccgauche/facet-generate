#![expect(unused)]

use facet::Facet;

use crate::reflection::opaque_proxy_fixtures::{UserId, WithoutFacet};

#[derive(Facet)]
pub struct SignInView {
    #[facet(opaque, proxy = UserId)]
    pub user_id: WithoutFacet,
}

#[derive(Facet)]
pub struct UserIdWrapper(#[facet(opaque, proxy = UserId)] WithoutFacet);

crate::test! { SignInView, UserIdWrapper for kotlin, swift, typescript, csharp }
