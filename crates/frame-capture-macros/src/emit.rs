use super::*;

pub(super) fn facade_path(path: SynPath) -> TokenStream2 {
    // Bare dependency names resolve from the extern prelude even if a local
    // module shadows them. Explicit roots already specify where to start.
    let local = path.segments.first().is_some_and(|segment| {
        let ident = &segment.ident;
        ident == "crate" || ident == "self" || ident == "super"
    });
    if local || path.leading_colon.is_some() {
        quote!(#path)
    } else {
        quote!(::#path)
    }
}

pub(super) fn capture_item_spec_tokens(
    variant: &CaptureIdVariantSpec,
    root: &TokenStream2,
) -> TokenStream2 {
    let id = &variant.id;
    let title = &variant.title;
    if let Some(description) = &variant.description {
        quote! {
            #root::CaptureItemSpec::with_description(#id, #title, #description)
        }
    } else {
        quote! {
            #root::CaptureItemSpec::new(#id, #title)
        }
    }
}

pub(super) fn route_spec_tokens(variant: &VariantSpec, root: &TokenStream2) -> TokenStream2 {
    let id = &variant.id;
    let title = &variant.title;
    let width = variant.width;
    let height = variant.height;

    quote! {
        #root::RouteSpec::new(
            #id,
            #title,
            #root::PixelSize::new(#width, #height),
        )
    }
}
