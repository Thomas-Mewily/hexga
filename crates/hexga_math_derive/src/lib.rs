#![doc = include_str!("../README.md")]
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use quote::quote;
use syn::{Fields, GenericParam, Ident, ItemStruct, Type, parse_macro_input};

/// Derive macro for fixed-size math vectors and structs.
///
/// Supports two kinds of structs:
///
/// 1. **Array-backed structs**:
///    - Wrapper around an array `[T; N]`.
///    - Implements `serde::Serialize` / `Deserialize` as a tuple/sequence.
///
///      ```ignore
///      #[math_vec]
///      pub struct Vector<T, const N: usize>(pub [T; N]);
///
///      let v = Vector([1, 2, 3]);
///      // Serialized as tuple: [1, 2, 3]
///      ```
///
/// 2. **Structure-based structs**:
///    - Each element has a name (e.g., `r, g, b, a` or `physic, magic, melee`).
///    - Implements `serde::Serialize` / `Deserialize` as a struct with named fields.
///    - Missing fields are allowed only if `#[non_exhaustive]` is used; they are automatically initialized with `Zero` (`<T as Zero>::ZERO`).
///    - Examples:
///
///      ```ignore
///      #[math_vec]
///      pub struct Color<T> { r: T, g: T, b: T, a: T }
///      // Serialized as struct: { "r": 255, "g": 127, "b": 0, "a": 255 }
///
///      #[math_vec]
///      #[non_exhaustive]
///      pub struct Damage<T> { physic: T, magic: T, melee: T }
///      // Serialized as struct: { "physic": 10, "magic": 5, "melee": 0 }
///      // Missing fields during deserialization get Zero
///      ```
#[proc_macro_attribute]
pub fn math_vec(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);

    let name = &input.ident;

    let hexga_math_crate = crate_name("hexga_math").unwrap_or_else(|_| FoundCrate::Name("hexga_math".to_string()));

    let crate_name_str = match hexga_math_crate {
        FoundCrate::Itself => "crate",
        FoundCrate::Name(ref name) => name,
    };

    let crate_ident = Ident::new(crate_name_str, proc_macro2::Span::call_site());

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let has_non_exhaustive = input.attrs.iter().any(|a| a.path().is_ident("non_exhaustive"));

    // Detect const generic
    let const_generic = input.generics.params.iter().find_map(|p| {
        if let GenericParam::Const(c) = p {
            Some(&c.ident)
        } else {
            None
        }
    });

    let dim = match (&input.fields, const_generic) {
        (Fields::Named(fields), None) => {
            let len = fields.named.len();
            quote! { #len }
        }

        (Fields::Unnamed(fields), None) => {
            let len = fields.unnamed.len();
            quote! { #len }
        }

        (Fields::Named(_), Some(_)) | (Fields::Unnamed(_), Some(_)) => {
            let mut fields_iter: Box<dyn Iterator<Item = &syn::Field>> = match &input.fields {
                Fields::Named(f) => Box::new(f.named.iter()),
                Fields::Unnamed(f) => Box::new(f.unnamed.iter()),
                Fields::Unit => unreachable!(),
            };
            let (Some(field), None) = (fields_iter.next(), fields_iter.next()) else {
                return syn::Error::new_spanned(&input.fields, "math_vec with const generic requires exactly one array field")
                    .to_compile_error()
                    .into();
            };

            match &field.ty {
                Type::Array(arr) => {
                    let len = &arr.len;
                    quote! { #len }
                }
                _ => {
                    return syn::Error::new_spanned(&field.ty, "expected an array field `[T; N]`").to_compile_error().into();
                }
            }
        }

        _ => {
            return syn::Error::new_spanned(&input, "math_vec only supports structs with named fields (or a single-array tuple struct with a const generic)")
                .to_compile_error()
                .into();
        }
    };

    let name_with_default_str = format!("{}WithDefault", input.ident);
    let name_with_default = Ident::new(&name_with_default_str, name.span());

    let mut generics_with_policy = input.generics.clone();
    generics_with_policy.params.push(syn::parse_quote!(Policy));

    let generic_type_ident = match input.generics.params.first() {
        Some(syn::GenericParam::Type(ty)) => &ty.ident,
        _ => panic!("Expected the first generic parameter to be the vector component type"),
    };

    generics_with_policy.make_where_clause().predicates.push(syn::parse_quote!(
        Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
    ));

    let (impl_generics_with_policy, ty_generics_with_policy, _where_clause_with_policy) = generics_with_policy.split_for_impl();

    //let name_coef_str = format!("{}Coef", &input.ident);
    //let name_coef = Ident::new(&name_coef_str, name.span());

    let is_array_struct = input.generics.params.iter().any(|p| matches!(p, syn::GenericParam::Const(_)));

    let names = [&name]; //, &name_coef];

    let [array_impl, specific_impl] = if is_array_struct {
        ::core::array::from_fn(|idx| {
            if idx <= 0 {
                let current_name = names[idx];

                quote! {
                    impl<T, const N: usize> #crate_ident::array::ArrayWithType<T, N> for #current_name<T, N>
                    {
                        type WithType<T2> = #current_name<T2, N>;
                    }
                    impl<T, const N : usize> #crate_ident::array::ArrayWithSize<T, N> for #current_name<T,N>
                    {
                        type WithSize<const M:usize>=#current_name<T,M>;
                    }

                    impl<T, const N : usize, Idx> ::core::ops::Index<Idx> for #current_name<T,N> where [T;N] : ::core::ops::Index<Idx>
                    {
                        type Output=<[T;N] as ::core::ops::Index<Idx>>::Output;
                        #[inline(always)]
                        fn index(&self, index: Idx) -> &Self::Output { <[T; N] as ::core::ops::Index<Idx>>::index(self.array(), index) }
                    }
                    impl<T, const N : usize, Idx> ::core::ops::IndexMut<Idx> for #current_name<T,N> where [T;N] : ::core::ops::IndexMut<Idx>
                    {
                        #[inline(always)]
                        fn index_mut(&mut self, index: Idx) -> &mut Self::Output { <[T; N] as ::core::ops::IndexMut<Idx>>::index_mut(self.array_mut(), index) }
                    }

                    impl<T, const N : usize> #crate_ident::hexga_core::collections::CollectionBijective for #current_name<T,N> {}
                    impl<T, const N : usize> #crate_ident::hexga_core::collections::Length for #current_name<T,N> { fn len(&self) -> usize { N }}
                    impl<T, const N: usize, Output: ?Sized> #crate_ident::hexga_core::collections::Collection<Output> for #current_name<T, N> where [T; N]: #crate_ident::hexga_core::collections::Collection<Output>
                    {
                        type Ref<'a> = <[T; N] as #crate_ident::hexga_core::collections::Collection<Output>>::Ref<'a> where Self: 'a, Output: 'a;
                    }
                    impl<T, const N: usize, Output: ?Sized> #crate_ident::hexga_core::collections::CollectionMut<Output> for #current_name<T, N> where [T; N]: #crate_ident::hexga_core::collections::CollectionMut<Output>
                    {
                        type RefMut<'a> = <[T; N] as #crate_ident::hexga_core::collections::CollectionMut<Output>>::RefMut<'a> where Self: 'a, Output: 'a;
                    }

                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::CollectionIndex<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::CollectionIndex<Idx>
                    {
                        type Output = <[T;N] as #crate_ident::hexga_core::collections::CollectionIndex<Idx>>::Output;
                        type Ref<'a> = <[T;N] as #crate_ident::hexga_core::collections::CollectionIndex<Idx>>::Ref<'a> where Self: 'a, Self::Output: 'a;
                    }
                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::Get<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::Get<Idx>
                    {

                        #[inline(always)]
                        fn get<'a>(&'a self, index: Idx) -> Option<Self::Ref<'a>> where Self::Output: 'a { #crate_ident::hexga_core::collections::Get::get(self.array(), index) }
                        #[inline(always)]
                        #[track_caller]
                        unsafe fn get_unchecked<'a>(&'a self, index: Idx) -> Self::Ref<'a> where Self::Output: 'a { unsafe { #crate_ident::hexga_core::collections::Get::get_unchecked(self.array(), index) } }
                    }
                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::TryGet<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::TryGet<Idx>
                    {
                        type Error = <[T;N] as #crate_ident::hexga_core::collections::TryGet<Idx>>::Error;

                        #[inline(always)]
                        fn try_get<'a>(&'a self, index: Idx) -> Result<Self::Ref<'a>, Self::Error> where Self::Output: 'a
                        {
                            #crate_ident::hexga_core::collections::TryGet::try_get(self.array(), index)
                        }
                    }
                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::CollectionIndexMut<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::CollectionIndexMut<Idx>
                    {
                        type OutputMut = <[T;N] as #crate_ident::hexga_core::collections::CollectionIndexMut<Idx>>::OutputMut;
                        type RefMut<'a> = <[T;N] as #crate_ident::hexga_core::collections::CollectionIndexMut<Idx>>::RefMut<'a> where Self: 'a, Self::OutputMut: 'a;
                    }
                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::GetMut<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::GetMut<Idx>
                    {
                        #[inline(always)]
                        fn get_mut<'a>(&'a mut self, index: Idx) -> Option<Self::RefMut<'a>> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::GetMut::get_mut(self.array_mut(), index) }
                        #[inline(always)]
                        #[track_caller]
                        unsafe fn get_unchecked_mut<'a>(&'a mut self, index: Idx) -> Self::RefMut<'a> where Self::OutputMut: 'a { unsafe { #crate_ident::hexga_core::collections::GetMut::get_unchecked_mut(self.array_mut(), index) } }
                    }
                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::TryGetMut<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::TryGetMut<Idx>
                    {
                        #[inline(always)]
                        fn try_get_mut<'a>(&'a mut self, index: Idx) -> Result<Self::RefMut<'a>, Self::Error> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::TryGetMut::try_get_mut(self.array_mut(), index) }
                    }


                    impl<T, const N : usize, Idx> #crate_ident::hexga_core::collections::GetManyMut<Idx> for #current_name<T,N> where [T;N] : #crate_ident::hexga_core::collections::GetManyMut<Idx>
                    {
                        #[inline(always)]
                        fn try_get_many_mut<'a, const N2: usize>(&'a mut self, indices: [Idx; N2]) -> Result<[Self::RefMut<'a>; N2], ManyMutError> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::GetManyMut::try_get_many_mut(self.array_mut(), indices) }
                        #[inline(always)]
                        fn get_many_mut<'a, const N2: usize>(&'a mut self, indices: [Idx; N2]) -> Option<[Self::RefMut<'a>; N2]> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::GetManyMut::get_many_mut(self.array_mut(), indices) }

                        #[inline(always)]
                        #[track_caller]
                        unsafe fn get_many_unchecked_mut<'a, const N2: usize>(&'a mut self, indices: [Idx; N2]) -> [Self::RefMut<'a>; N2] where Self::OutputMut: 'a { unsafe { #crate_ident::hexga_core::collections::GetManyMut::get_many_unchecked_mut(self.array_mut(), indices) } }
                    }


                    impl<T, const N : usize> ::core::iter::IntoIterator for #current_name<T,N> where [T;N] : ::core::iter::IntoIterator
                    {
                        type Item = <[T;N] as ::core::iter::IntoIterator>::Item;
                        type IntoIter = <[T;N] as ::core::iter::IntoIterator>::IntoIter;

                        #[inline]
                        fn into_iter(self) -> Self::IntoIter
                        {
                            ::core::iter::IntoIterator::into_iter(<[T; N] as ::core::convert::From<Self>>::from(self))
                        }
                    }

                    impl<'a, T, const N : usize> ::core::iter::IntoIterator for &'a #current_name<T,N> where &'a [T;N] : ::core::iter::IntoIterator
                    {
                        type Item = <&'a [T;N] as ::core::iter::IntoIterator>::Item;
                        type IntoIter = <&'a [T;N] as ::core::iter::IntoIterator>::IntoIter;

                        #[inline]
                        fn into_iter(self) -> Self::IntoIter
                        {
                            let array: &[T; N] = <#current_name<T, N> as ::core::convert::AsRef<[T; N]>>::as_ref(self);
                            ::core::iter::IntoIterator::into_iter(array)
                        }
                    }

                    impl<'a, T, const N : usize> ::core::iter::IntoIterator for &'a mut #current_name<T,N> where &'a mut [T;N] : ::core::iter::IntoIterator
                    {
                        type Item = <&'a mut [T;N] as ::core::iter::IntoIterator>::Item;
                        type IntoIter = <&'a mut [T;N] as ::core::iter::IntoIterator>::IntoIter;

                        #[inline]
                        fn into_iter(self) -> Self::IntoIter {
                            let array: &mut [T; N] = <#current_name<T, N> as ::core::convert::AsMut<[T; N]>>::as_mut(self);
                            ::core::iter::IntoIterator::into_iter(array)
                        }
                    }


                    impl<T, const N : usize> #crate_ident::Map for #current_name<T,N>
                    {
                        type Item=T;
                        #[inline(always)]
                        fn map<F>(self, f: F) -> Self where F: FnMut(T) -> T {
                            let array: [T; N] = <Self as ::core::convert::Into<[T; N]>>::into(self);
                            let output = <[T; N] as #crate_ident::Map>::map(array, f);
                            <Self as ::core::convert::From<[T; N]>>::from(output)
                        }
                    }
                    impl<T, const N : usize> #crate_ident::MapInto for #current_name<T,N>
                    {
                        type Item = T;
                        type WithType<R> = #current_name<R,N>;
                        #[inline(always)]
                        fn map_into<F, R>(self, f: F) -> Self::WithType<R> where F: FnMut(T) -> R {
                            let array: [T; N] = <Self as ::core::convert::Into<[T; N]>>::into(self);
                            let output = <[T; N] as #crate_ident::MapInto>::map_into(array, f);
                            <Self::WithType<R> as ::core::convert::From<[R; N]>>::from(output)
                        }
                    }
                    impl<T, const N : usize> #crate_ident::MapZip for #current_name<T,N>
                    {
                        #[inline(always)]
                        fn map_zip<F, const M: usize>(this: [Self; M], mut f: F) -> Self where F: FnMut([T; M]) -> T {
                            let mut iters: [::core::array::IntoIter<T, N>; M] = this.map(|v| {
                                ::core::iter::IntoIterator::into_iter(<Self as ::core::convert::Into<[T; N]>>::into(v))
                            });
                            let output: [T; N] = ::core::array::from_fn(|_| f(::core::array::from_fn(|j| unsafe {
                                ::core::iter::Iterator::next(&mut iters[j]).unwrap_unchecked()
                            })));
                            <Self as ::core::convert::From<[T; N]>>::from(output)
                        }
                    }
                    impl<T, const N : usize> #crate_ident::MapZipInto for #current_name<T,N>
                    {
                        #[inline(always)]
                        fn map_zip_into<F, R, const M: usize>(this: [Self; M], mut f: F) -> Self::WithType<R> where F: FnMut([T; M]) -> R {
                            let mut iters: [::core::array::IntoIter<T, N>; M] = this.map(|v| {
                                ::core::iter::IntoIterator::into_iter(<Self as ::core::convert::Into<[T; N]>>::into(v))
                            });
                            let output: [R; N] = ::core::array::from_fn(|_| f(::core::array::from_fn(|j| unsafe {
                                ::core::iter::Iterator::next(&mut iters[j]).unwrap_unchecked()
                            })));
                            <Self::WithType<R> as ::core::convert::From<[R; N]>>::from(output)
                        }
                    }
                    // Too small to be worth many threads: the regular maps.
                    impl<T, const N : usize> #crate_ident::ParMap for #current_name<T,N> {}
                    impl<T, const N : usize> #crate_ident::ParMapInto for #current_name<T,N> {}
                    impl<T, const N : usize> #crate_ident::ParMapZip for #current_name<T,N> {}
                    impl<T, const N : usize> #crate_ident::ParMapZipInto for #current_name<T,N> {}

                    #crate_ident::map_on::map_on_operator_binary!(
                        (($trait_name: tt, $fn_name: tt)) =>
                        {
                            impl<T, const N : usize> ::core::ops::$trait_name<Self> for #current_name<T,N>
                                where T: ::core::ops::$trait_name<T>
                            {
                                type Output=#current_name<<T as ::core::ops::$trait_name<T>>::Output,N>;
                                #[inline(always)]
                                fn $fn_name(self, rhs: Self) -> Self::Output {
                                    <Self as #crate_ident::MapZipInto>::map_with_into(self, rhs, |a, b| <T as ::core::ops::$trait_name<T>>::$fn_name(a, b))
                                }
                            }

                            impl<T, const N : usize> ::core::ops::$trait_name<T> for #current_name<T,N> where T: ::core::ops::$trait_name<T> + Copy
                            {
                                type Output=#current_name<<T as ::core::ops::$trait_name<T>>::Output,N>;
                                #[inline(always)]
                                fn $fn_name(self, rhs: T) -> Self::Output {
                                    let array: [T; N] = <Self as ::core::convert::Into<[T; N]>>::into(self);
                                    let output = <[T; N] as #crate_ident::MapInto>::map_into(array, |v| <T as ::core::ops::$trait_name<T>>::$fn_name(v, rhs));
                                    <Self::Output as ::core::convert::From<[<T as ::core::ops::$trait_name<T>>::Output; N]>>::from(output)
                                }
                            }
                        }
                    );

                    impl<T, const N : usize> #crate_ident::RemEuclid<Self> for #current_name<T,N>
                        where T: #crate_ident::RemEuclid<T>
                    {
                        type Output = #current_name<<T as #crate_ident::RemEuclid<T>>::Output,N>;
                        #[inline]
                        fn rem_euclid(self, rhs: Self) -> Self::Output {
                            <Self as #crate_ident::MapZipInto>::map_with_into(self, rhs, |a, b| <T as #crate_ident::RemEuclid<T>>::rem_euclid(a, b))
                        }
                        // Todo: impl it once try_map is available
                    }

                    impl<T, const N : usize> #crate_ident::Pow<Self> for #current_name<T,N>
                        where T: #crate_ident::Pow<T>
                    {
                        type Output = #current_name<<T as #crate_ident::Pow<T>>::Output,N>;
                        #[inline]
                        fn pow(self, exp: Self) -> Self::Output {
                            <Self as #crate_ident::MapZipInto>::map_with_into(self, exp, |a, b| <T as #crate_ident::Pow<T>>::pow(a, b))
                        }
                    }


                    #crate_ident::map_on::map_on_operator_assign!(
                        (($trait_name: tt, $fn_name: tt)) =>
                        {
                            impl<T, const N : usize> ::core::ops::$trait_name<Self> for #current_name<T,N> where T: ::core::ops::$trait_name
                            {
                                #[inline(always)]
                                fn $fn_name(&mut self, rhs: Self)
                                {
                                    let arr: [T; N] = <Self as ::core::convert::Into<[T; N]>>::into(rhs);
                                    let left = self.array_mut();
                                    ::core::iter::Iterator::for_each(
                                        ::core::iter::Iterator::zip(
                                            ::core::iter::IntoIterator::into_iter(left.iter_mut()),
                                            ::core::iter::IntoIterator::into_iter(arr),
                                        ),
                                        |(a, b)| <T as ::core::ops::$trait_name>::$fn_name(a, b),
                                    );
                                }
                            }

                            impl<T, const N : usize> ::core::ops::$trait_name<&Self> for #current_name<T,N> where T: ::core::ops::$trait_name + Copy
                            {
                                #[inline(always)]
                                fn $fn_name(&mut self, rhs: &Self) { <Self as ::core::ops::$trait_name<Self>>::$fn_name(self, *rhs) }
                            }
                        }
                    );

                    // ================= Unary =========

                    impl<T, const N : usize> ::core::ops::Not for #current_name<T,N> where T: ::core::ops::Not
                    {
                        type Output = #current_name<T::Output,N>;
                        #[inline(always)]
                        fn not(self) -> Self::Output { <Self as #crate_ident::MapInto>::map_into(self, <T as ::core::ops::Not>::not) }
                    }

                    impl<T, const N : usize> ::core::ops::Neg for #current_name<T,N> where T: ::core::ops::Neg
                    {
                        type Output = #current_name<T::Output,N>;
                        #[inline(always)]
                        fn neg(self) -> Self::Output { <Self as #crate_ident::MapInto>::map_into(self, <T as ::core::ops::Neg>::neg) }
                    }

                    // ================= Iter =========

                    impl<T, const N : usize> ::core::iter::Sum for #current_name<T,N> where Self : #crate_ident::Zero + ::core::ops::Add<Self,Output = Self>
                    {
                        #[inline]
                        fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                            ::core::iter::Iterator::fold(iter, <Self as #crate_ident::Zero>::ZERO, |a, b| <Self as ::core::ops::Add<Self>>::add(a, b))
                        }
                    }

                    impl<T, const N : usize> ::core::iter::Product for #current_name<T,N> where Self : #crate_ident::One + ::core::ops::Mul<Self,Output = Self>
                    {
                        #[inline]
                        fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
                            ::core::iter::Iterator::fold(iter, <Self as #crate_ident::One>::ONE, |a, b| <Self as ::core::ops::Mul<Self>>::mul(a, b))
                        }
                    }

                    unsafe impl<T, const N : usize> #crate_ident::hexga_core::bit::BitAllUsed for #current_name<T,N> where T:BitAllUsed {}
                    unsafe impl<T, const N : usize> #crate_ident::hexga_core::bit::BitZero for #current_name<T,N> where T: BitZero {}
                    impl<T, const N : usize> #crate_ident::hexga_core::bit::BitPattern for #current_name<T,N> where T: BitPattern, [T::Bits;N] : BitAnyPattern
                    {
                        type Bits = [T::Bits;N];

                        #[inline]
                        fn is_bit_pattern_valid(bits: &Self::Bits) -> bool {
                            let mut bits = ::core::iter::IntoIterator::into_iter(bits);
                            ::core::iter::Iterator::all(&mut bits, |b| <T as #crate_ident::hexga_core::bit::BitPattern>::is_bit_pattern_valid(b))
                        }
                    }

                    #crate_ident::map_on::map_on_constant!
                    (
                        (($trait_name: tt, $constant_name: tt)) =>
                        {
                            impl<T, const N:usize> #crate_ident::$trait_name for #current_name<T,N> where T: #crate_ident::$trait_name + ::core::marker::Copy
                            {
                                const $constant_name: Self = Self::from_array(<[T; N] as #crate_ident::$trait_name>::$constant_name);
                            }
                        }
                    );

                    #crate_ident::map_on::map_on_std_fmt!(
                        ($trait_name :ident) =>
                        {
                            impl<T, const N : usize> ::core::fmt::$trait_name  for #current_name<T,N> where T: ::core::fmt::$trait_name
                            {
                                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result
                                {
                                    write!(f, "(")?;
                                    let mut it = ::core::iter::Iterator::peekable(::core::iter::IntoIterator::into_iter(self.array()));
                                    while let Some(v) = ::core::iter::Iterator::next(&mut it)
                                    {
                                        <T as ::core::fmt::$trait_name>::fmt(v, f)?;
                                        if it.peek().is_some()
                                        {
                                            write!(f, ", ")?;
                                        }
                                    }
                                    write!(f, ")")
                                }
                            }
                        }
                    );
                }
            } else {
                quote! {
                    #[cfg(feature = "serde")]
                    impl<T, const N: usize> #crate_ident::serde::Serialize for #name<T, N>
                        where T: #crate_ident::serde::Serialize,
                    {
                        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                        where
                            S: #crate_ident::serde::Serializer,
                        {
                            let arr = <#name<T, N> as #crate_ident::array::AsArray<T, N>>::as_array(self);
                            let mut tup = <S as #crate_ident::serde::Serializer>::serialize_tuple(serializer, N)?;
                            let mut items = ::core::iter::IntoIterator::into_iter(arr);
                            while let Some(item) = ::core::iter::Iterator::next(&mut items) {
                                #crate_ident::serde::ser::SerializeTuple::serialize_element(&mut tup, item)?;
                            }
                            #crate_ident::serde::ser::SerializeTuple::end(tup)
                        }
                    }

                    #[cfg(feature = "serde")]
                    const _ : () =
                    {
                        // Thank serde for not supporting the deserialization of variadic array...
                        #[derive(Debug)]
                        struct Arr<T, const N: usize>(pub [T;N]);

                        impl<'de, T, const N: usize> #crate_ident::serde::Deserialize<'de> for #name<T,N>
                            where T: #crate_ident::serde::Deserialize<'de>
                        {
                            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                            where
                                D: #crate_ident::serde::Deserializer<'de>,
                            {
                                struct ArrVisitor<T, const N: usize>(::core::marker::PhantomData<T>);

                                impl<'de, T, const N: usize> #crate_ident::serde::de::Visitor<'de> for ArrVisitor<T, N>
                                where
                                    T: #crate_ident::serde::Deserialize<'de>,
                                {
                                    type Value = Arr<T, N>;

                                    fn expecting(&self, formatter: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                                        write!(formatter, "an {} of length {}", ::core::any::type_name::<#name<T,N>>(), N)
                                    }

                                    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
                                    where
                                        A: #crate_ident::serde::de::SeqAccess<'de>,
                                    {
                                        // SAFETY: We'll ensure every element is initialized or properly dropped
                                        let mut data: [::core::mem::MaybeUninit<T>; N] = unsafe { ::core::mem::MaybeUninit::uninit().assume_init() };
                                        for i in 0..N {
                                            match <A as #crate_ident::serde::de::SeqAccess<'de>>::next_element::<T>(&mut seq)? {
                                                Some(value) => data[i] = ::core::mem::MaybeUninit::new(value),
                                                None => {
                                                    if ::core::mem::needs_drop::<T>() {
                                                        // Drop any already initialized elements before returning
                                                        for j in 0..i {
                                                            unsafe { ::core::ptr::drop_in_place(data[j].as_mut_ptr()) };
                                                        }
                                                    }
                                                    return Err(::serde::de::Error::invalid_length(i, &self));
                                                }
                                            }
                                        }

                                        // Ensure no extra elements
                                        if <A as #crate_ident::serde::de::SeqAccess<'de>>::next_element::<::serde::de::IgnoredAny>(&mut seq)?.is_some() {
                                            if ::core::mem::needs_drop::<T>() {
                                                for i in 0..N {
                                                    unsafe { ::core::ptr::drop_in_place(data[i].as_mut_ptr()) };
                                                }
                                            }
                                            return Err(::serde::de::Error::invalid_length(N + 1, &self));
                                        }

                                        // SAFETY: All elements are initialized
                                        let result = unsafe { ::core::ptr::read(&data as *const _ as *const [T;N]) };
                                        Ok(Arr(result))
                                    }
                                }

                                <D as #crate_ident::serde::Deserializer<'de>>::deserialize_tuple(deserializer, N, ArrVisitor::<T, N>(::core::marker::PhantomData)).map(|arr| <#name<T, N> as ::core::convert::From<[T; N]>>::from(arr.0))
                            }
                        }
                    };


                    #[cfg(feature = "serde")]
                    impl<T, Policy, const N: usize> #crate_ident::serde::Serialize for #name_with_default #ty_generics_with_policy
                        where
                        #name<T, N>: #crate_ident::serde::Serialize,
                        Policy: #crate_ident::ConstantPolicy<T>,
                    {
                        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                        where
                            S: #crate_ident::serde::Serializer,
                        {
                            <#name<T, N> as #crate_ident::serde::Serialize>::serialize(&self.value, serializer)
                        }
                    }

                    #[cfg(feature = "serde")]
                    const _ : () =
                    {
                        impl<'de, T, Policy, const N: usize> #crate_ident::serde::Deserialize<'de> for #name_with_default #ty_generics_with_policy
                            where
                            #name<T, N> : #crate_ident::serde::Deserialize<'de>,
                            Policy: #crate_ident::ConstantPolicy<T>,
                        {
                            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                            where
                                D: #crate_ident::serde::Deserializer<'de>,
                            {
                                Ok(Self::new(<#name<T, N> as #crate_ident::serde::Deserialize<'de>>::deserialize(deserializer)?))
                            }
                        }
                    };
                }
            }
        })
    } else {
        ::core::array::from_fn(|idx| {
            if idx <= 0 {
                let current_name = names[idx];

                quote! {
                    impl<T> #crate_ident::array::ArrayWithType<T, #dim> for #current_name<T>
                    {
                        type WithType<T2> = #current_name<T2>;
                    }
                    impl<T, Idx> ::core::ops::Index<Idx> for #current_name<T> where [T;#dim] : ::core::ops::Index<Idx>
                    {
                        type Output=<[T;#dim] as ::core::ops::Index<Idx>>::Output;
                        #[inline(always)]
                        fn index(&self, index: Idx) -> &Self::Output { <[T; #dim] as ::core::ops::Index<Idx>>::index(self.array(), index) }
                    }
                    impl<T, Idx> ::core::ops::IndexMut<Idx> for #current_name<T> where [T;#dim] : ::core::ops::IndexMut<Idx>
                    {
                        #[inline(always)]
                        fn index_mut(&mut self, index: Idx) -> &mut Self::Output { <[T; #dim] as ::core::ops::IndexMut<Idx>>::index_mut(self.array_mut(), index) }
                    }

                    impl<T> #crate_ident::hexga_core::collections::CollectionBijective for #current_name<T> {}
                    impl<T> #crate_ident::hexga_core::collections::Length for #current_name<T> { fn len(&self) -> usize { #dim }}
                    impl<T, Output: ?Sized> #crate_ident::hexga_core::collections::Collection<Output> for #current_name<T> where [T; #dim]: #crate_ident::hexga_core::collections::Collection<Output>
                    {
                        type Ref<'a> = <[T; #dim] as #crate_ident::hexga_core::collections::Collection<Output>>::Ref<'a> where Self: 'a, Output: 'a;
                    }
                    impl<T, Output: ?Sized> #crate_ident::hexga_core::collections::CollectionMut<Output> for #current_name<T> where [T; #dim]: #crate_ident::hexga_core::collections::CollectionMut<Output>
                    {
                        type RefMut<'a> = <[T; #dim] as #crate_ident::hexga_core::collections::CollectionMut<Output>>::RefMut<'a> where Self: 'a, Output: 'a;
                    }

                    impl<T, Idx> #crate_ident::hexga_core::collections::CollectionIndex<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::CollectionIndex<Idx>
                    {
                        type Output = <[T;#dim] as #crate_ident::hexga_core::collections::CollectionIndex<Idx>>::Output;
                        type Ref<'a> = <[T;#dim] as #crate_ident::hexga_core::collections::CollectionIndex<Idx>>::Ref<'a> where Self: 'a, Self::Output: 'a;
                    }
                    impl<T, Idx> #crate_ident::hexga_core::collections::Get<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::Get<Idx>
                    {

                        #[inline(always)]
                        fn get<'a>(&'a self, index: Idx) -> Option<Self::Ref<'a>> where Self::Output: 'a { #crate_ident::hexga_core::collections::Get::get(self.array(), index) }
                        #[inline(always)]
                        #[track_caller]
                        unsafe fn get_unchecked<'a>(&'a self, index: Idx) -> Self::Ref<'a> where Self::Output: 'a { unsafe { #crate_ident::hexga_core::collections::Get::get_unchecked(self.array(), index) } }
                    }
                    impl<T, Idx> #crate_ident::hexga_core::collections::TryGet<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::TryGet<Idx>
                    {
                        type Error = <[T;#dim] as #crate_ident::hexga_core::collections::TryGet<Idx>>::Error;

                        #[inline(always)]
                        fn try_get<'a>(&'a self, index: Idx) -> Result<Self::Ref<'a>, Self::Error> where Self::Output: 'a { #crate_ident::hexga_core::collections::TryGet::try_get(self.array(), index) }
                    }
                    impl<T, Idx> #crate_ident::hexga_core::collections::CollectionIndexMut<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::CollectionIndexMut<Idx>
                    {
                        type OutputMut = <[T;#dim] as #crate_ident::hexga_core::collections::CollectionIndexMut<Idx>>::OutputMut;
                        type RefMut<'a> = <[T;#dim] as #crate_ident::hexga_core::collections::CollectionIndexMut<Idx>>::RefMut<'a> where Self: 'a, Self::OutputMut: 'a;
                    }
                    impl<T, Idx> #crate_ident::hexga_core::collections::GetMut<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::GetMut<Idx>
                    {
                        #[inline(always)]
                        fn get_mut<'a>(&'a mut self, index: Idx) -> Option<Self::RefMut<'a>> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::GetMut::get_mut(self.array_mut(), index) }
                        #[inline(always)]
                        #[track_caller]
                        unsafe fn get_unchecked_mut<'a>(&'a mut self, index: Idx) -> Self::RefMut<'a> where Self::OutputMut: 'a { unsafe { #crate_ident::hexga_core::collections::GetMut::get_unchecked_mut(self.array_mut(), index) } }
                    }
                    impl<T, Idx> #crate_ident::hexga_core::collections::TryGetMut<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::TryGetMut<Idx>
                    {
                        #[inline(always)]
                        fn try_get_mut<'a>(&'a mut self, index: Idx) -> Result<Self::RefMut<'a>, Self::Error> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::TryGetMut::try_get_mut(self.array_mut(), index) }
                    }


                    impl<T, Idx> #crate_ident::hexga_core::collections::GetManyMut<Idx> for #current_name<T> where [T;#dim] : #crate_ident::hexga_core::collections::GetManyMut<Idx>
                    {
                        #[inline(always)]
                        fn try_get_many_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::GetManyMut::try_get_many_mut(self.array_mut(), indices) }
                        #[inline(always)]
                        fn get_many_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> Option<[Self::RefMut<'a>; N]> where Self::OutputMut: 'a { #crate_ident::hexga_core::collections::GetManyMut::get_many_mut(self.array_mut(), indices) }
                        #[inline(always)]
                        #[track_caller]
                        unsafe fn get_many_unchecked_mut<'a, const N: usize>(&'a mut self, indices: [Idx; N]) -> [Self::RefMut<'a>; N] where Self::OutputMut: 'a { unsafe { #crate_ident::hexga_core::collections::GetManyMut::get_many_unchecked_mut(self.array_mut(), indices) } }
                    }


                    impl<T> ::core::iter::IntoIterator for #current_name<T> where [T;#dim] : ::core::iter::IntoIterator
                    {
                        type Item = <[T;#dim] as ::core::iter::IntoIterator>::Item;
                        type IntoIter = <[T;#dim] as ::core::iter::IntoIterator>::IntoIter;

                        #[inline]
                        fn into_iter(self) -> Self::IntoIter
                        {
                            ::core::iter::IntoIterator::into_iter(<[T; #dim] as ::core::convert::From<Self>>::from(self))
                        }
                    }

                    impl<'a, T> ::core::iter::IntoIterator for &'a #current_name<T> where &'a [T;#dim] : ::core::iter::IntoIterator
                    {
                        type Item = <&'a [T;#dim] as ::core::iter::IntoIterator>::Item;
                        type IntoIter = <&'a [T;#dim] as ::core::iter::IntoIterator>::IntoIter;

                        #[inline]
                        fn into_iter(self) -> Self::IntoIter {
                            let array: &[T; #dim] = <#current_name<T> as ::core::convert::AsRef<[T; #dim]>>::as_ref(self);
                            ::core::iter::IntoIterator::into_iter(array)
                        }
                    }

                    impl<'a, T> ::core::iter::IntoIterator for &'a mut #current_name<T> where &'a mut [T;#dim] : ::core::iter::IntoIterator
                    {
                        type Item = <&'a mut [T;#dim] as ::core::iter::IntoIterator>::Item;
                        type IntoIter = <&'a mut [T;#dim] as ::core::iter::IntoIterator>::IntoIter;

                        #[inline]
                        fn into_iter(self) -> Self::IntoIter {
                            let array: &mut [T; #dim] = <#current_name<T> as ::core::convert::AsMut<[T; #dim]>>::as_mut(self);
                            ::core::iter::IntoIterator::into_iter(array)
                        }
                    }

                    impl<T> #crate_ident::Map for #current_name<T>
                    {
                        type Item=T;
                        #[inline(always)]
                        fn map<F>(self, f: F) -> Self where F: FnMut(T) -> T {
                            let array: [T; #dim] = <Self as ::core::convert::Into<[T; #dim]>>::into(self);
                            let output = <[T; #dim] as #crate_ident::Map>::map(array, f);
                            <Self as ::core::convert::From<[T; #dim]>>::from(output)
                        }
                    }
                    impl<T> #crate_ident::MapInto for #current_name<T>
                    {
                        type Item = T;
                        type WithType<R> = #current_name<R>;
                        #[inline(always)]
                        fn map_into<F, R>(self, f: F) -> Self::WithType<R> where F: FnMut(T) -> R {
                            let array: [T; #dim] = <Self as ::core::convert::Into<[T; #dim]>>::into(self);
                            let output = <[T; #dim] as #crate_ident::MapInto>::map_into(array, f);
                            <Self::WithType<R> as ::core::convert::From<[R; #dim]>>::from(output)
                        }
                    }
                    impl<T> #crate_ident::MapZip for #current_name<T>
                    {
                        #[inline(always)]
                        fn map_zip<F, const M: usize>(this: [Self; M], mut f: F) -> Self where F: FnMut([T; M]) -> T {
                            let mut iters: [::core::array::IntoIter<T, #dim>; M] = this.map(|v| {
                                ::core::iter::IntoIterator::into_iter(<Self as ::core::convert::Into<[T; #dim]>>::into(v))
                            });
                            let output: [T; #dim] = ::core::array::from_fn(|_| f(::core::array::from_fn(|j| unsafe {
                                ::core::iter::Iterator::next(&mut iters[j]).unwrap_unchecked()
                            })));
                            <Self as ::core::convert::From<[T; #dim]>>::from(output)
                        }
                    }
                    impl<T> #crate_ident::MapZipInto for #current_name<T>
                    {
                        #[inline(always)]
                        fn map_zip_into<F, R, const M: usize>(this: [Self; M], mut f: F) -> Self::WithType<R> where F: FnMut([T; M]) -> R {
                            let mut iters: [::core::array::IntoIter<T, #dim>; M] = this.map(|v| {
                                ::core::iter::IntoIterator::into_iter(<Self as ::core::convert::Into<[T; #dim]>>::into(v))
                            });
                            let output: [R; #dim] = ::core::array::from_fn(|_| f(::core::array::from_fn(|j| unsafe {
                                ::core::iter::Iterator::next(&mut iters[j]).unwrap_unchecked()
                            })));
                            <Self::WithType<R> as ::core::convert::From<[R; #dim]>>::from(output)
                        }
                    }
                    // Too small to be worth many threads: the regular maps.
                    impl<T> #crate_ident::ParMap for #current_name<T> {}
                    impl<T> #crate_ident::ParMapInto for #current_name<T> {}
                    impl<T> #crate_ident::ParMapZip for #current_name<T> {}
                    impl<T> #crate_ident::ParMapZipInto for #current_name<T> {}
                    #crate_ident::map_on::map_on_operator_binary!(
                        (($trait_name: tt, $fn_name: tt)) =>
                        {
                            impl<T> ::core::ops::$trait_name<Self> for #current_name<T>
                                where T: $trait_name<T>
                            {
                                type Output=#current_name<<T as ::core::ops::$trait_name<T>>::Output>;
                                #[inline(always)]
                                fn $fn_name(self, rhs: Self) -> Self::Output {
                                    <Self as #crate_ident::MapZipInto>::map_with_into(self, rhs, |a, b| <T as ::core::ops::$trait_name<T>>::$fn_name(a, b))
                                }
                            }

                            impl<T> ::core::ops::$trait_name<T> for #current_name<T> where T: $trait_name<T> + Copy
                            {
                                type Output=#current_name<<T as ::core::ops::$trait_name<T>>::Output>;
                                #[inline(always)]
                                fn $fn_name(self, rhs: T) -> Self::Output {
                                    let array: [T; #dim] = <Self as ::core::convert::Into<[T; #dim]>>::into(self);
                                    let output = <[T; #dim] as #crate_ident::MapInto>::map_into(array, |v| <T as ::core::ops::$trait_name<T>>::$fn_name(v, rhs));
                                    <Self::Output as ::core::convert::From<[<T as ::core::ops::$trait_name<T>>::Output; #dim]>>::from(output)
                                }
                            }
                        }
                    );

                    impl<T> #crate_ident::RemEuclid<Self> for #current_name<T>
                        where T: #crate_ident::RemEuclid<T>
                    {
                        type Output = #current_name<<T as #crate_ident::RemEuclid<T>>::Output>;
                        #[inline]
                        fn rem_euclid(self, rhs: Self) -> Self::Output {
                            <Self as #crate_ident::MapZipInto>::map_with_into(self, rhs, |a, b| <T as #crate_ident::RemEuclid<T>>::rem_euclid(a, b))
                        }
                        // Todo: impl it once try_map is available
                    }

                    impl<T> #crate_ident::Pow<Self> for #current_name<T>
                        where T: #crate_ident::Pow<T>
                    {
                        type Output = #current_name<<T as #crate_ident::Pow<T>>::Output>;
                        #[inline]
                        fn pow(self, exp: Self) -> Self::Output {
                            <Self as #crate_ident::MapZipInto>::map_with_into(self, exp, |a, b| <T as #crate_ident::Pow<T>>::pow(a, b))
                        }
                    }

                    #crate_ident::map_on::map_on_operator_assign!(
                        (($trait_name: tt, $fn_name: tt)) =>
                        {
                            impl<T> ::core::ops::$trait_name<Self> for #current_name<T> where T: $trait_name
                            {
                                #[inline(always)]
                                fn $fn_name(&mut self, rhs: Self)
                                {
                                    let arr: [T; #dim] = <Self as ::core::convert::Into<[T; #dim]>>::into(rhs);
                                    let left = self.array_mut();
                                    ::core::iter::Iterator::for_each(
                                        ::core::iter::Iterator::zip(
                                            ::core::iter::IntoIterator::into_iter(left.iter_mut()),
                                            ::core::iter::IntoIterator::into_iter(arr),
                                        ),
                                        |(a, b)| <T as ::core::ops::$trait_name>::$fn_name(a, b),
                                    );
                                }
                            }

                            impl<T> ::core::ops::$trait_name<&Self> for #current_name<T> where T: $trait_name + Copy
                            {
                                #[inline(always)]
                                fn $fn_name(&mut self, rhs: &Self) { <Self as ::core::ops::$trait_name<Self>>::$fn_name(self, *rhs) }
                            }
                        }
                    );

                    // ================= Unary =========

                    impl<T> ::core::ops::Not for #current_name<T> where T: ::core::ops::Not
                    {
                        type Output = #current_name<T::Output>;
                        #[inline(always)]
                        fn not(self) -> Self::Output { <Self as #crate_ident::MapInto>::map_into(self, <T as ::core::ops::Not>::not) }
                    }

                    impl<T> ::core::ops::Neg for #current_name<T> where T: ::core::ops::Neg
                    {
                        type Output = #current_name<T::Output>;
                        #[inline(always)]
                        fn neg(self) -> Self::Output { <Self as #crate_ident::MapInto>::map_into(self, <T as ::core::ops::Neg>::neg) }
                    }

                    // ================= Iter =========

                    impl<T> ::core::iter::Sum for #current_name<T> where Self : #crate_ident::Zero + ::core::ops::Add<Self,Output = Self>
                    {
                        #[inline]
                        fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                            ::core::iter::Iterator::fold(iter, <Self as #crate_ident::Zero>::ZERO, |a, b| <Self as ::core::ops::Add<Self>>::add(a, b))
                        }
                    }

                    impl<T> ::core::iter::Product for #current_name<T> where Self : #crate_ident::One + ::core::ops:: Mul<Self,Output = Self>
                    {
                        #[inline]
                        fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
                            ::core::iter::Iterator::fold(iter, <Self as #crate_ident::One>::ONE, |a, b| <Self as ::core::ops::Mul<Self>>::mul(a, b))
                        }
                    }

                    unsafe impl<T> #crate_ident::hexga_core::bit::BitAllUsed for #current_name<T> where T:BitAllUsed {}
                    unsafe impl<T> #crate_ident::hexga_core::bit::BitZero for #current_name<T> where T: BitZero {}
                    impl<T> #crate_ident::hexga_core::bit::BitPattern for #current_name<T> where T: BitPattern, [T::Bits;#dim] : BitAnyPattern
                    {
                        type Bits = [T::Bits;#dim];

                        #[inline]
                        fn is_bit_pattern_valid(bits: &Self::Bits) -> bool {
                            let mut bits = ::core::iter::IntoIterator::into_iter(bits);
                            ::core::iter::Iterator::all(&mut bits, |b| <T as #crate_ident::hexga_core::bit::BitPattern>::is_bit_pattern_valid(b))
                        }
                    }

                    #crate_ident::map_on::map_on_constant!
                    (
                        (($trait_name: tt, $constant_name: tt)) =>
                        {
                            impl<T> #crate_ident::$trait_name for #current_name<T> where T: #crate_ident::$trait_name + ::core::marker::Copy
                            {
                                const $constant_name: Self = Self::from_array(<[T; #dim] as #crate_ident::$trait_name>::$constant_name);
                            }
                        }
                    );

                    #crate_ident::map_on::map_on_std_fmt!(
                        ($trait_name :ident) =>
                        {
                            impl<T> ::core::fmt::$trait_name for #current_name<T> where T: ::core::fmt::$trait_name
                            {
                                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result
                                {
                                    write!(f, "(")?;
                                    let mut it = ::core::iter::Iterator::peekable(::core::iter::IntoIterator::into_iter(self.array()));
                                    while let Some(v) = ::core::iter::Iterator::next(&mut it)
                                    {
                                        <T as ::core::fmt::$trait_name>::fmt(v, f)?;
                                        if it.peek().is_some()
                                        {
                                            write!(f, ", ")?;
                                        }
                                    }
                                    write!(f, ")")
                                }
                            }
                        }
                    );
                }
            } else {
                if !has_non_exhaustive {
                    // serialize like a tuple
                    quote! {
                        #[cfg(feature = "serde")]
                        impl<T> #crate_ident::serde::Serialize for #name<T>
                        where
                            T: #crate_ident::serde::Serialize,
                        {
                            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                            where
                                S: #crate_ident::serde::Serializer,
                            {
                                let arr = <#name<T> as #crate_ident::array::AsArray<T, #dim>>::as_array(self);
                                let mut tup = <S as #crate_ident::serde::Serializer>::serialize_tuple(serializer, #dim)?;
                                let mut items = ::core::iter::IntoIterator::into_iter(arr);
                                while let Some(item) = ::core::iter::Iterator::next(&mut items) {
                                    #crate_ident::serde::ser::SerializeTuple::serialize_element(&mut tup, item)?;
                                }
                                #crate_ident::serde::ser::SerializeTuple::end(tup)
                            }
                        }

                        #[cfg(feature = "serde")]
                        const _ : () =
                        {
                            // Thank serde for not supporting the deserialization of variadic array...
                            #[derive(Debug)]
                            struct Arr<T>(pub [T; #dim]);

                            impl<'de, T> #crate_ident::serde::Deserialize<'de> for #name<T> where T: #crate_ident::serde::Deserialize<'de>
                            {
                                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                                where
                                    D: #crate_ident::serde::Deserializer<'de>,
                                {
                                    struct ArrVisitor<T>(::core::marker::PhantomData<T>);

                                    impl<'de, T> #crate_ident::serde::de::Visitor<'de> for ArrVisitor<T>
                                    where
                                        T: #crate_ident::serde::Deserialize<'de>,
                                    {
                                        type Value = Arr<T>;

                                        fn expecting(&self, formatter: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                                            write!(formatter, "an {}", ::core::any::type_name::<#name<T>>())
                                        }

                                        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
                                        where
                                            A: #crate_ident::serde::de::SeqAccess<'de>,
                                        {
                                            // SAFETY: We'll ensure every element is initialized or properly dropped
                                            let mut data: [::core::mem::MaybeUninit<T>; #dim] = unsafe { ::core::mem::MaybeUninit::uninit().assume_init() };
                                            for i in 0..#dim {
                                                match <A as #crate_ident::serde::de::SeqAccess<'de>>::next_element::<T>(&mut seq)? {
                                                    Some(value) => data[i] = ::core::mem::MaybeUninit::new(value),
                                                    None => {
                                                        if ::core::mem::needs_drop::<T>() {
                                                            // Drop any already initialized elements before returning
                                                            for j in 0..i {
                                                                unsafe { ::core::ptr::drop_in_place(data[j].as_mut_ptr()) };
                                                            }
                                                        }
                                                        return Err(::serde::de::Error::invalid_length(i, &self));
                                                    }
                                                }
                                            }

                                            // Ensure no extra elements
                                            if <A as #crate_ident::serde::de::SeqAccess<'de>>::next_element::<::serde::de::IgnoredAny>(&mut seq)?.is_some() {
                                                if ::core::mem::needs_drop::<T>() {
                                                    for i in 0..#dim {
                                                        unsafe { ::core::ptr::drop_in_place(data[i].as_mut_ptr()) };
                                                    }
                                                }
                                                return Err(::serde::de::Error::invalid_length(#dim + 1, &self));
                                            }

                                            // SAFETY: All elements are initialized
                                            let result = unsafe { ::core::ptr::read(&data as *const _ as *const [T; #dim]) };
                                            Ok(Arr(result))
                                        }
                                    }

                                <D as #crate_ident::serde::Deserializer<'de>>::deserialize_tuple(deserializer, #dim, ArrVisitor::<T>(::core::marker::PhantomData)).map(|arr| <#name<T> as ::core::convert::From<[T; #dim]>>::from(arr.0))
                                }
                            }
                        };

                        #[cfg(feature = "serde")]
                        impl<T, Policy> #crate_ident::serde::Serialize for #name_with_default #ty_generics_with_policy
                            where
                            #name<T>: #crate_ident::serde::Serialize,
                            Policy: #crate_ident::ConstantPolicy<T>,
                        {
                            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                            where
                                S: #crate_ident::serde::Serializer,
                            {
                                <#name<T> as #crate_ident::serde::Serialize>::serialize(&self.value, serializer)
                            }
                        }

                        #[cfg(feature = "serde")]
                        const _ : () =
                        {
                            impl<'de, T, Policy> #crate_ident::serde::Deserialize<'de> for #name_with_default #ty_generics_with_policy
                                where
                                #name<T> : #crate_ident::serde::Deserialize<'de>,
                                Policy: #crate_ident::ConstantPolicy<T>,
                            {
                                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                                where
                                    D: #crate_ident::serde::Deserializer<'de>,
                                {
                                    Ok(Self::new(<#name<T> as #crate_ident::serde::Deserialize<'de>>::deserialize(deserializer)?))
                                }
                            }
                        };
                    }
                } else {
                    let fields = match &input.fields {
                        syn::Fields::Named(f) => &f.named,
                        _ => {
                            return syn::Error::new_spanned(&input, "math_vec only supports structs with named fields").to_compile_error();
                        }
                    };

                    // serialize field by field
                    let field_idents: Vec<_> = fields.iter().map(|f| f.ident.as_ref().unwrap()).collect();
                    //let field_names: Vec<_> = field_idents.iter().map(|f| f.to_string()).collect();
                    let num_fields = field_idents.len();

                    let name_str = name.to_string();
                    //let name_coef_str = name_coef.to_string();

                    quote! {
                        #[cfg(feature = "serde")]
                        impl<'de, T> #crate_ident::serde::Serialize for #name<T>
                        where
                            T: #crate_ident::serde::Serialize
                        {
                            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                            where
                                S: #crate_ident::serde::Serializer
                            {
                                let mut state = <S as #crate_ident::serde::Serializer>::serialize_struct(serializer, stringify!(#name), #num_fields)?;
                                #(
                                    #crate_ident::serde::ser::SerializeStruct::serialize_field(
                                        &mut state,
                                        stringify!(#field_idents),
                                        &self.#field_idents,
                                    )?;
                                )*
                                #crate_ident::serde::ser::SerializeStruct::end(state)
                            }
                        }

                        #[cfg(feature = "serde")]
                        impl<'de, T> #crate_ident::serde::Deserialize<'de> for #name<T>
                        where
                            T: #crate_ident::serde::Deserialize<'de> + ::core::default::Default,
                        {
                            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                            where
                                D: #crate_ident::serde::Deserializer<'de>,
                            {
                                #[derive(::serde::Deserialize)]
                                #[allow(non_camel_case_types)]
                                #[serde(rename = #name_str)]

                                struct __Temp<T>
                                where
                                    T: ::core::default::Default,
                                {
                                    #( #[serde(default = "::core::default::Default::default")] #field_idents: T, )*
                                }

                                // Use super::#name to construct the original type
                                let temp = <__Temp::<T> as #crate_ident::serde::Deserialize<'de>>::deserialize(deserializer)?;
                                Ok(#name {
                                    #(#field_idents: temp.#field_idents),*
                                })
                            }
                        }

                        #[cfg(feature = "serde")]
                        impl<T, Policy> #crate_ident::serde::Serialize for #name_with_default #ty_generics_with_policy
                            where
                            T: #crate_ident::serde::Serialize,
                            Policy: #crate_ident::ConstantPolicy<T>,
                        {
                            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                            where
                                S: #crate_ident::serde::Serializer,
                            {
                                <#name<T> as #crate_ident::serde::Serialize>::serialize(&self.value, serializer)
                            }
                        }

                        #[cfg(feature = "serde")]
                        const _ : () =
                        {
                            impl<'de, T, Policy> #crate_ident::serde::Deserialize<'de> for #name_with_default #ty_generics_with_policy
                                where
                                T : #crate_ident::serde::Deserialize<'de>,
                                Policy: #crate_ident::ConstantPolicy<T>,
                            {
                                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                                where
                                    D: #crate_ident::serde::Deserializer<'de>,
                                {
                                    fn __default_val<T, Policy>() -> T
                                    where
                                        Policy: #crate_ident::ConstantPolicy<T>,
                                    {
                                        <Policy as #crate_ident::ConstantPolicy<T>>::CONSTANT
                                    }

                                    #[derive(::serde::Deserialize)]
                                    #[allow(non_camel_case_types)]
                                    #[serde(rename = #name_str)]
                                    struct __Temp<T, Policy>
                                    where
                                        Policy: #crate_ident::ConstantPolicy<T>,
                                    {
                                        #( #[serde(default = "__default_val::<T, Policy>")] #field_idents: T, )*

                                        #[serde(skip)]
                                        __phantom_policy : ::core::marker::PhantomData<Policy>,
                                    }

                                    // Use super::#name to construct the original type
                                    let temp = <__Temp::<T, Policy> as #crate_ident::serde::Deserialize<'de>>::deserialize(deserializer)?;
                                    Ok(Self::new(#name {
                                        #(#field_idents: temp.#field_idents),*
                                    }))
                                }
                            }
                        };

                    }
                }
            }
        })
    };

    fn where_with_bounds(base: Option<&syn::WhereClause>, generics: &syn::Generics, bound: syn::Path) -> syn::WhereClause {
        let mut wc = base.cloned().unwrap_or_else(|| syn::WhereClause {
            where_token: Default::default(),
            predicates: Default::default(),
        });

        wc.predicates.extend::<Vec<syn::WherePredicate>>(
            generics
                .type_params()
                .map(|p| {
                    let ident = &p.ident;
                    syn::parse_quote!(#ident: #bound)
                })
                .collect(),
        );

        wc
    }

    let clone_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::clone::Clone));
    let copy_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::marker::Copy));
    let partial_eq_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::cmp::PartialEq));
    let eq_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::cmp::Eq));
    let partial_ord_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::cmp::PartialOrd));
    let ord_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::cmp::Ord));
    let hash_where_clause = where_with_bounds(where_clause, &input.generics, syn::parse_quote!(::core::hash::Hash));

    let [basic_impl] = ::core::array::from_fn(|idx| {
        let current_name = names[idx];
        quote! {


            impl #impl_generics #current_name #ty_generics {
                pub const LEN: usize = #dim;

                #[doc(hidden)]
                #[allow(dead_code)]
                pub(crate) const IS_VALID: () =
                {
                    assert!(std::mem::size_of::<Self>() == ::core::mem::size_of::<[T;#dim]>());
                };

                #[inline]
                pub const fn from_array(array : [T;#dim]) -> Self
                {
                    let _ = Self::IS_VALID;
                    let s = unsafe { ::core::ptr::read(&array as *const [T;#dim] as *const Self) };
                    ::core::mem::forget(array);
                    s
                }

                #[inline]
                pub const fn to_array(self) -> [T;#dim]
                {
                    let _ = Self::IS_VALID;
                    let s = unsafe { ::core::ptr::read(&self as *const Self as *const [T;#dim]) };
                    ::core::mem::forget(self);
                    s
                }

                #[inline(always)]
                pub const fn array(&self) -> &[T; #dim] { let _ = Self::IS_VALID; unsafe { ::core::mem::transmute(self) } }
                #[inline(always)]
                pub const fn array_mut(&mut self) -> &mut[T; #dim] { let _ = Self::IS_VALID; unsafe { ::core::mem::transmute(self) } }

                #crate_ident::impl_number_basic_trait!();
            }

            impl #impl_generics ::core::convert::From<[T; #dim]> for #current_name #ty_generics { fn from(value: [T; #dim]) -> Self { Self::from_array(value) } }
            impl #impl_generics ::core::convert::From<#current_name #ty_generics> for [T; #dim] { fn from(value: #current_name #ty_generics) -> Self { value.to_array() } }

            impl #impl_generics ::core::convert::AsRef<[T; #dim]> for #current_name #ty_generics { fn as_ref(&self) -> &[T; #dim] { self.array() } }
            impl #impl_generics ::core::convert::AsMut<[T; #dim]> for #current_name #ty_generics { fn as_mut(&mut self) -> &mut [T; #dim] { self.array_mut() } }


            impl #impl_generics ::core::clone::Clone for #current_name #ty_generics #clone_where_clause
            {
                #[inline]
                fn clone(&self) -> Self {
                    let array = <[T; #dim] as ::core::clone::Clone>::clone(self.array());
                    <Self as ::core::convert::From<[T; #dim]>>::from(array)
                }
            }
            impl #impl_generics ::core::marker::Copy for #current_name #ty_generics #copy_where_clause {}

            impl #impl_generics ::core::cmp::PartialEq for #current_name #ty_generics #partial_eq_where_clause
            {
                #[inline]
                fn eq(&self, rhs : &Self) -> bool { self.array() == rhs.array() }
            }
            impl #impl_generics ::core::cmp::Eq for #current_name #ty_generics #eq_where_clause {}

            impl #impl_generics ::core::cmp::PartialOrd for #current_name #ty_generics #partial_ord_where_clause
            {
                #[inline]
                fn partial_cmp(&self, rhs : &Self) -> ::core::option::Option<::core::cmp::Ordering> { ::core::cmp::PartialOrd::partial_cmp(self.array(), rhs.array()) }
            }
            impl #impl_generics ::core::cmp::Ord for #current_name #ty_generics #ord_where_clause
            {
                #[inline]
                fn cmp(&self, rhs : &Self) -> ::core::cmp::Ordering { ::core::cmp::Ord::cmp(self.array(), rhs.array()) }
            }

            impl #impl_generics ::core::hash::Hash for #current_name #ty_generics #hash_where_clause
            {
                #[inline]
                fn hash<H>(&self, state: &mut H) where H: ::core::hash::Hasher {
                    ::core::hash::Hash::hash(<Self as ::core::convert::AsRef<[T; #dim]>>::as_ref(self), state);
                }
            }

            impl #impl_generics #crate_ident::array::Array<T, #dim> for #current_name #ty_generics
            {
                #[inline(always)]
                fn array(&self) -> &[T; #dim] { self.array() }
                #[inline(always)]
                fn array_mut(&mut self) -> &mut[T; #dim] { self.array_mut() }
            }
        }
    });

    let expanded = quote! {
        #input
        #basic_impl

        #array_impl
        #specific_impl

        /// Used to define default value,
        /// and different deserialization based on a constant for non_exhaustive/missing field.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct #name_with_default #impl_generics_with_policy
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            pub value: #name #ty_generics,
            phantom: ::core::marker::PhantomData<Policy>,
        }


        impl #impl_generics_with_policy ::core::default::Default for #name_with_default #ty_generics_with_policy
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            #[inline]
            fn default() -> Self {
                Self::new(#name :: #ty_generics :: from_array(::core::array::from_fn(|_| <Policy as #crate_ident::ConstantPolicy<#generic_type_ident>>::CONSTANT)))
            }
        }


        impl #impl_generics_with_policy ::core::convert::From<#name #ty_generics> for #name_with_default #ty_generics_with_policy
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            #[inline]
            fn from(value: #name #ty_generics) -> Self {
                Self::new(value)
            }
        }
        impl #impl_generics_with_policy ::core::convert::From<#name_with_default #ty_generics_with_policy> for #name #ty_generics
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            #[inline]
            fn from(value: #name_with_default #ty_generics_with_policy) -> Self {
                value.into_value()
            }
        }

        impl #impl_generics_with_policy ::core::convert::AsRef<#name #ty_generics> for #name_with_default #ty_generics_with_policy
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            #[inline]
            fn as_ref(&self) -> &#name #ty_generics {
                &self.value
            }
        }

        impl #impl_generics_with_policy ::core::convert::AsMut<#name #ty_generics> for #name_with_default #ty_generics_with_policy
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            #[inline]
            fn as_mut(&mut self) -> &mut #name #ty_generics {
                &mut self.value
            }
        }

        impl #impl_generics_with_policy #name_with_default #ty_generics_with_policy
            where Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            #[inline]
            pub const fn new(value: #name #ty_generics) -> Self { Self { value, phantom: ::core::marker::PhantomData }}
            #[inline]
            pub fn into_value(self) -> #name #ty_generics { self.value }
        }

        impl #impl_generics_with_policy #crate_ident::default::WithDefault<#generic_type_ident, Policy> for #name #ty_generics
            where
            Self : #crate_ident::hexga_core::cfg::CfgSerialize + for<'de> #crate_ident::hexga_core::cfg::CfgDeserialize<'de>,
            #generic_type_ident: #crate_ident::hexga_core::cfg::CfgSerialize + for<'de> #crate_ident::hexga_core::cfg::CfgDeserialize<'de>,
            Policy: #crate_ident::ConstantPolicy<#generic_type_ident>
        {
            type WithDefault = #name_with_default #ty_generics_with_policy;
        }


        /*
        impl<T,Policy> Default for #name_with_default<T,Policy>
            where Policy: #crate_ident::ConstantPolicy<T>
        {
            #[inline]
            fn default() -> Self {
                Self::new(Policy::CONSTANT)
            }
        }
        */
    };

    expanded.into()
}

// Todo: add some method to iter with the field name,
// or some method to only iter in non default field (non zero or non one for coef) : iter() -> impl Iterator<Item=(&'static str,T)>
