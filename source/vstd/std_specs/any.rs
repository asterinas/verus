#![allow(unused_imports)]

use super::super::prelude::*;
#[cfg(feature = "alloc")]
use alloc::boxed::Box;
#[cfg(feature = "alloc")]
use core::alloc::Allocator;
use core::any::Any;
use core::any::TypeId;

verus! {

pub assume_specification<T: ?Sized + 'static>[ TypeId::of::<T> ]() -> (r: TypeId)
    ensures
        r == type_id::<T>(),
;

pub assume_specification[ <TypeId as PartialEq<TypeId>>::eq ](x: &TypeId, y: &TypeId) -> (r: bool)
    ensures
        r == (*x == *y),
;

/// `core::any::Any`.
#[verifier::external_trait_specification]
pub trait ExAny: 'static {
    type ExternalTraitSpecificationFor: Any;
}

/// `<dyn Any>::is::<T>()`.
pub assume_specification<T: Any>[ <dyn Any>::is::<T> ](x: &dyn Any) -> (r: bool)
    ensures
        r == (type_id_of(x) == type_id::<T>()),
;

/// `<dyn Any>::downcast_ref::<T>()`.
pub assume_specification<T: Any>[ <dyn Any>::downcast_ref::<T> ](x: &dyn Any) -> (r: Option<&T>)
    ensures
        r is Some <==> type_id_of(x) == type_id::<T>(),
        r is Some ==> r->Some_0 == dyn_value::<T, _>(x),
;

/// `Box<dyn Any>::downcast::<T>()`.
#[cfg(feature = "alloc")]
pub assume_specification<A: Allocator, T: Any>[ <Box<dyn Any, A>>::downcast::<T> ](
    x: Box<dyn Any, A>,
) -> (r: Result<Box<T, A>, Box<dyn Any, A>>)
    ensures
        r is Ok <==> type_id_of(&*x) == type_id::<T>(),
        r is Ok ==> *r->Ok_0 == dyn_value::<T, _>(&*x),
        r is Err ==> r->Err_0 == x,
;

} // verus!
