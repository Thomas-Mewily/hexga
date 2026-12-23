//! A deliberately small Rust-syntax frontend for Hexga fragment shaders.
use proc_macro::TokenStream;
use quote::quote;
use syn::{Expr, FnArg, ItemFn, Lit, Pat, ReturnType, Stmt, Type, parse_macro_input};

/// Translates one Rust-like `fn fragment(input: Fragment) -> GVec4` to a WGSL source string.
///
/// Supports Hexga GPU types (`Gfloat`, `GVec2`, `GVec3`, `GVec4`), typed or inferred
/// `let` bindings, arithmetic, field access, constructors (`gvec2` to `gvec4`),
/// built-in shader functions, and `pow_sin` / `pow_cos` as calls or methods.
/// The final expression becomes the fragment return value. This is a small
/// source translator, so unsupported Rust syntax produces a compile error.
#[proc_macro]
pub fn wgsl(input: TokenStream) -> TokenStream {
    let function = parse_macro_input!(input as ItemFn);
    match translate(&function) {
        Ok(source) => quote!(#source).into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Keeps the Rust function callable on the CPU and generates `fragment_wgsl()`.
/// Pass the generated source to `Shader::wgsl`.
#[proc_macro_attribute]
pub fn wgsl_shader(args: TokenStream, input: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(proc_macro::Span::call_site().into(), "#[wgsl_shader] takes no arguments")
            .to_compile_error()
            .into();
    }
    let function = parse_macro_input!(input as ItemFn);
    match translate(&function) {
        Ok(source) => {
            let name = quote::format_ident!("{}_wgsl", function.sig.ident);
            let visibility = &function.vis;
            quote! {
                #function
                #visibility fn #name() -> &'static str { #source }
            }
            .into()
        }
        Err(error) => error.to_compile_error().into(),
    }
}

fn translate(function: &ItemFn) -> syn::Result<String> {
    if function.sig.ident != "fragment" || function.sig.asyncness.is_some() || !function.sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(&function.sig, "expected a non-generic `fn fragment(input: Fragment) -> GVec4`"));
    }
    let mut args = Vec::new();
    for arg in &function.sig.inputs {
        let FnArg::Typed(arg) = arg else {
            return Err(syn::Error::new_spanned(arg, "shader arguments must have a type"));
        };
        args.push(format!("{}: {}", pattern_name(&arg.pat)?, type_name(&arg.ty)?));
    }
    let ReturnType::Type(_, output) = &function.sig.output else {
        return Err(syn::Error::new_spanned(&function.sig, "a shader must return GVec4"));
    };
    if type_name(output)? != "vec4<f32>" {
        return Err(syn::Error::new_spanned(output, "a fragment shader must return GVec4"));
    }
    let mut body = String::new();
    for (index, statement) in function.block.stmts.iter().enumerate() {
        body.push_str("    ");
        body.push_str(&statement_wgsl(statement, index + 1 == function.block.stmts.len())?);
        body.push('\n');
    }
    Ok(format!("fn fragment({}) -> vec4<f32> {{\n{body}}}", args.join(", ")))
}

fn pattern_name(pattern: &Pat) -> syn::Result<String> {
    match pattern {
        Pat::Ident(ident) if ident.by_ref.is_none() && ident.subpat.is_none() => Ok(ident.ident.to_string()),
        _ => Err(syn::Error::new_spanned(pattern, "use a simple variable name")),
    }
}

fn type_name(ty: &Type) -> syn::Result<&'static str> {
    let Type::Path(path) = ty else {
        return Err(syn::Error::new_spanned(ty, "use a Hexga GPU math type"));
    };
    let Some(name) = path.path.get_ident() else {
        return Err(syn::Error::new_spanned(ty, "use an unqualified Hexga GPU math type"));
    };
    match name.to_string().as_str() {
        "Gfloat" | "GpuFloat" | "f32" => Ok("f32"),
        "GVec2" => Ok("vec2<f32>"),
        "GVec3" => Ok("vec3<f32>"),
        "GVec4" => Ok("vec4<f32>"),
        "Fragment" => Ok("Fragment"),
        "bool" => Ok("bool"),
        _ => Err(syn::Error::new_spanned(ty, "unsupported shader type; use Gfloat, GVec2, GVec3, GVec4, or Fragment")),
    }
}

fn statement_wgsl(statement: &Stmt, last: bool) -> syn::Result<String> {
    match statement {
        Stmt::Local(local) => {
            let (pattern, ty) = match &local.pat {
                Pat::Type(pat) => (&*pat.pat, Some(type_name(&pat.ty)?)),
                pat => (pat, None),
            };
            let name = pattern_name(pattern)?;
            let Some(init) = &local.init else {
                return Err(syn::Error::new_spanned(local, "shader variables need an initializer"));
            };
            let keyword = if matches!(pattern, Pat::Ident(ident) if ident.mutability.is_some()) { "var" } else { "let" };
            let annotation = ty.map_or(String::new(), |ty| format!(": {ty}"));
            Ok(format!("{keyword} {name}{annotation} = {};", expr_wgsl(&init.expr)?))
        }
        Stmt::Expr(expr, semi) => {
            if semi.is_none() && last && !matches!(expr, Expr::Return(_)) {
                Ok(format!("return {};", expr_wgsl(expr)?))
            } else {
                Ok(format!("{};", expr_wgsl(expr)?))
            }
        }
        _ => Err(syn::Error::new_spanned(statement, "only `let` bindings and expressions are supported in shaders")),
    }
}

fn expr_wgsl(expr: &Expr) -> syn::Result<String> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Float(value) => Ok(value.base10_digits().to_owned()),
            Lit::Int(value) => Ok(value.base10_digits().to_owned()),
            Lit::Bool(value) => Ok(value.value.to_string()),
            _ => Err(syn::Error::new_spanned(expr, "unsupported shader literal")),
        },
        Expr::Path(path) => path.path.get_ident().map(ToString::to_string).ok_or_else(|| syn::Error::new_spanned(expr, "use a simple shader variable")),
        Expr::Field(field) => {
            let member = match &field.member {
                syn::Member::Named(name) => name.to_string(),
                syn::Member::Unnamed(index) => index.index.to_string(),
            };
            Ok(format!("{}.{}", expr_wgsl(&field.base)?, member))
        }
        Expr::Paren(paren) => Ok(format!("({})", expr_wgsl(&paren.expr)?)),
        Expr::Group(group) => expr_wgsl(&group.expr),
        Expr::Unary(unary) => {
            let op = match unary.op {
                syn::UnOp::Neg(_) => "-",
                syn::UnOp::Not(_) => "!",
                _ => return Err(syn::Error::new_spanned(expr, "unsupported unary operator")),
            };
            Ok(format!("{op}({})", expr_wgsl(&unary.expr)?))
        }
        Expr::Binary(binary) => {
            let op = match binary.op {
                syn::BinOp::Add(_) => "+", syn::BinOp::Sub(_) => "-", syn::BinOp::Mul(_) => "*", syn::BinOp::Div(_) => "/",
                syn::BinOp::Rem(_) => "%", syn::BinOp::Eq(_) => "==", syn::BinOp::Ne(_) => "!=",
                syn::BinOp::Lt(_) => "<", syn::BinOp::Le(_) => "<=", syn::BinOp::Gt(_) => ">", syn::BinOp::Ge(_) => ">=",
                syn::BinOp::And(_) => "&&", syn::BinOp::Or(_) => "||",
                _ => return Err(syn::Error::new_spanned(expr, "unsupported shader operator")),
            };
            Ok(format!("({} {op} {})", expr_wgsl(&binary.left)?, expr_wgsl(&binary.right)?))
        }
        Expr::Call(call) => {
            let Expr::Path(path) = &*call.func else {
                return Err(syn::Error::new_spanned(expr, "use a simple shader function name"));
            };
            let Some(name) = path.path.get_ident() else {
                return Err(syn::Error::new_spanned(expr, "use a simple shader function name"));
            };
            let rust_name = name.to_string();
            let name = function_name(&rust_name)?;
            let args = call.args.iter().map(expr_wgsl).collect::<syn::Result<Vec<_>>>()?;
            Ok(format!("{name}({})", args.join(", ")))
        }
        Expr::MethodCall(call) => {
            let rust_name = call.method.to_string();
            let name = function_name(&rust_name)?;
            let mut args = vec![expr_wgsl(&call.receiver)?];
            args.extend(call.args.iter().map(expr_wgsl).collect::<syn::Result<Vec<_>>>()?);
            Ok(format!("{name}({})", args.join(", ")))
        }
        Expr::Return(value) => Ok(format!("return {}", value.expr.as_deref().map(expr_wgsl).transpose()?.unwrap_or_default())),
        _ => Err(syn::Error::new_spanned(expr, "unsupported Rust expression in WGSL shader")),
    }
}

fn function_name(name: &str) -> syn::Result<&str> {
    match name {
        "gvec2" => Ok("vec2<f32>"), "gvec3" => Ok("vec3<f32>"), "gvec4" => Ok("vec4<f32>"),
        "waveform" | "scalar_field" | "sawtooth" | "triangle_wave" | "square_wave" | "abs_pow_sin" | "abs_pow_cos" | "pow_sin" | "pow_cos" | "sin" | "cos" | "abs" | "pow" | "min" | "max" | "clamp" |
        "mix" | "length" | "normalize" | "dot" | "time" | "param" | "sample_0" | "sample_1" |
        "sample_2" | "sample_3" => Ok(name),
        _ => Err(syn::Error::new(proc_macro::Span::call_site().into(), format!("unsupported shader function `{name}`"))),
    }
}
