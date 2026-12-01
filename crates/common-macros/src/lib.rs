use proc_macro::{Delimiter, Group, Ident, Punct, Spacing, Span, TokenStream, TokenTree};

fn kind(ident: &str) -> TokenStream {
  TokenStream::from_iter([
    TokenTree::Punct(Punct::new(':', Spacing::Joint)),
    TokenTree::Punct(Punct::new(':', Spacing::Alone)),
    TokenTree::Ident(Ident::new("common", Span::call_site())),
    TokenTree::Punct(Punct::new(':', Spacing::Joint)),
    TokenTree::Punct(Punct::new(':', Spacing::Alone)),
    TokenTree::Ident(Ident::new("FileKind", Span::call_site())),
    TokenTree::Punct(Punct::new(':', Spacing::Joint)),
    TokenTree::Punct(Punct::new(':', Spacing::Alone)),
    TokenTree::Ident(Ident::new(ident, Span::call_site())),
  ])
}

#[proc_macro]
pub fn file_kind(_input: TokenStream) -> TokenStream {
  TokenStream::from_iter([
    TokenTree::Ident(Ident::new("if", Span::call_site())),
    TokenTree::Ident(Ident::new("cfg", Span::call_site())),
    TokenTree::Punct(Punct::new('!', Spacing::Alone)),
    TokenTree::Group(Group::new(
      Delimiter::Parenthesis,
      TokenStream::from(TokenTree::Ident(Ident::new("test", Span::call_site()))),
    )),
    TokenTree::Group(Group::new(
      Delimiter::Brace,
      TokenStream::from_iter([kind("Sample")]),
    )),
    TokenTree::Ident(Ident::new("else", Span::call_site())),
    TokenTree::Group(Group::new(
      Delimiter::Brace,
      TokenStream::from_iter([kind("Input")]),
    )),
  ])
}
