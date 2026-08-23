use getset::Getters;
use typed_builder::TypedBuilder;

#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationValue {
    String(String),
    Int(i128),
    Float(f64),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct Annotation {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default)]
    args: Vec<AnnotationValue>,

    #[getset(get = "pub")]
    #[builder(default)]
    props: Vec<(String, AnnotationValue)>,

    #[getset(get = "pub")]
    #[builder(default)]
    children: Vec<Annotation>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum File {
    Source(SourceFile),
    Generate(GenerateFile),
}

impl File {
    pub fn path(&self) -> &String {
        match self {
            File::Source(f) => f.path(),
            File::Generate(f) => f.path(),
        }
    }

    pub fn annotations(&self) -> &Vec<Annotation> {
        match self {
            File::Source(f) => f.annotations(),
            File::Generate(f) => f.annotations(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct SourceFile {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    path: String,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    imports: Vec<ImportDeclaration>,

    #[getset(get = "pub")]
    #[builder(default)]
    exports: Vec<ExportDeclaration>,

    #[getset(get = "pub")]
    #[builder(default)]
    declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct GenerateFile {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    path: String,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    sources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct ImportDeclaration {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    module_specifier: String,

    #[getset(get = "pub")]
    #[builder(default)]
    default_import: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    namespace_import: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    named_imports: Vec<NamedBinding>,

    #[getset(get = "pub")]
    #[builder(default)]
    is_type_only: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct ExportDeclaration {
    #[getset(get = "pub")]
    #[builder(default)]
    module_specifier: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    named_exports: Vec<NamedBinding>,

    #[getset(get = "pub")]
    #[builder(default)]
    namespace_export: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    is_type_only: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct NamedBinding {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default)]
    alias: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    is_type_only: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Declaration {
    Class(ClassDeclaration),
    Interface(InterfaceDeclaration),
    Enum(EnumDeclaration),
    TypeAlias(TypeAliasDeclaration),
    Function(FunctionDeclaration),
    Variable(VariableStatement),
}

impl Declaration {
    pub fn name(&self) -> Option<&String> {
        match self {
            Declaration::Class(d) => d.name().as_ref(),
            Declaration::Interface(d) => Some(d.name()),
            Declaration::Enum(d) => Some(d.name()),
            Declaration::TypeAlias(d) => Some(d.name()),
            Declaration::Function(d) => d.name().as_ref(),
            Declaration::Variable(_) => None,
        }
    }

    pub fn is_exported(&self) -> bool {
        match self {
            Declaration::Class(d) => *d.is_exported(),
            Declaration::Interface(d) => *d.is_exported(),
            Declaration::Enum(d) => *d.is_exported(),
            Declaration::TypeAlias(d) => *d.is_exported(),
            Declaration::Function(d) => *d.is_exported(),
            Declaration::Variable(d) => *d.is_exported(),
        }
    }

    pub fn annotations(&self) -> &Vec<Annotation> {
        match self {
            Declaration::Class(d) => d.annotations(),
            Declaration::Interface(d) => d.annotations(),
            Declaration::Enum(d) => d.annotations(),
            Declaration::TypeAlias(d) => d.annotations(),
            Declaration::Function(d) => d.annotations(),
            Declaration::Variable(d) => d.annotations(),
        }
    }

    pub fn line(&self) -> u32 {
        match self {
            Declaration::Class(d) => *d.line(),
            Declaration::Interface(d) => *d.line(),
            Declaration::Enum(d) => *d.line(),
            Declaration::TypeAlias(d) => *d.line(),
            Declaration::Function(d) => *d.line(),
            Declaration::Variable(d) => *d.line(),
        }
    }
    pub fn members(&self) -> &[Member] {
        match self {
            Declaration::Class(d) => d.members(),
            Declaration::Interface(d) => d.members(),
            Declaration::Enum(d) => d.members(),
            Declaration::TypeAlias(d) => d.members(),
            Declaration::Function(_) | Declaration::Variable(_) => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct ClassDeclaration {
    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    name: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    is_exported: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_default_export: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_abstract: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    has_declare_keyword: bool,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    extends: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    implements: Vec<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    type_params: Vec<TypeParameter>,

    #[getset(get = "pub")]
    #[builder(default)]
    members: Vec<Member>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct InterfaceDeclaration {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default)]
    is_exported: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    extends: Vec<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    type_params: Vec<TypeParameter>,

    #[getset(get = "pub")]
    #[builder(default)]
    members: Vec<Member>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct EnumDeclaration {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default)]
    is_exported: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_const: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    members: Vec<Member>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct TypeAliasDeclaration {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default)]
    is_exported: bool,

    #[getset(get = "pub")]
    #[builder(setter(into))]
    ty: String,

    #[getset(get = "pub")]
    #[builder(default)]
    members: Vec<Member>,

    #[getset(get = "pub")]
    #[builder(default)]
    type_params: Vec<TypeParameter>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct FunctionDeclaration {
    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    name: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    is_exported: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_default_export: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_async: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    has_declare_keyword: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    type_params: Vec<TypeParameter>,

    #[getset(get = "pub")]
    #[builder(default)]
    params: Vec<Parameter>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    return_type: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct VariableStatement {
    #[getset(get = "pub")]
    #[builder(default)]
    declaration_kind: VariableKind,

    #[getset(get = "pub")]
    #[builder(default)]
    is_exported: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_default_export: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    has_declare_keyword: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    declarations: Vec<VariableDeclaration>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VariableKind {
    #[default]
    Const,
    Let,
    Var,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct VariableDeclaration {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    ty: Option<String>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    initializer: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Member {
    Property(Property),
    Method(Method),
    Constructor(Constructor),
    Accessor(Accessor),
    IndexSignature(IndexSignature),
    EnumMember(EnumMember),
}

impl Member {
    pub fn name(&self) -> Option<&String> {
        match self {
            Member::Property(m) => Some(m.name()),
            Member::Method(m) => Some(m.name()),
            Member::Accessor(m) => Some(m.name()),
            Member::EnumMember(m) => Some(m.name()),
            Member::Constructor(_) | Member::IndexSignature(_) => None,
        }
    }

    pub fn annotations(&self) -> &Vec<Annotation> {
        match self {
            Member::Property(m) => m.annotations(),
            Member::Method(m) => m.annotations(),
            Member::Constructor(m) => m.annotations(),
            Member::Accessor(m) => m.annotations(),
            Member::IndexSignature(m) => m.annotations(),
            Member::EnumMember(m) => m.annotations(),
        }
    }

    pub fn line(&self) -> u32 {
        match self {
            Member::Property(m) => *m.line(),
            Member::Method(m) => *m.line(),
            Member::Constructor(m) => *m.line(),
            Member::Accessor(m) => *m.line(),
            Member::IndexSignature(m) => *m.line(),
            Member::EnumMember(m) => *m.line(),
        }
    }

    pub fn params(&self) -> &[Parameter] {
        match self {
            Member::Method(m) => m.params(),
            Member::Constructor(m) => m.params(),
            Member::Accessor(m) => m.params(),
            Member::Property(_) | Member::IndexSignature(_) | Member::EnumMember(_) => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct Property {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    ty: Option<String>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    initializer: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    has_question_token: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    has_exclamation_token: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_static: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_readonly: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_abstract: bool,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option))]
    scope: Option<Scope>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct Method {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default)]
    type_params: Vec<TypeParameter>,

    #[getset(get = "pub")]
    #[builder(default)]
    params: Vec<Parameter>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    return_type: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    has_question_token: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_static: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_async: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_abstract: bool,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option))]
    scope: Option<Scope>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct Constructor {
    #[getset(get = "pub")]
    #[builder(default)]
    params: Vec<Parameter>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option))]
    scope: Option<Scope>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct Accessor {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    kind: AccessorKind,

    #[getset(get = "pub")]
    #[builder(default)]
    params: Vec<Parameter>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    return_type: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    is_static: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_abstract: bool,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option))]
    scope: Option<Scope>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessorKind {
    Get,
    Set,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct IndexSignature {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    key_name: String,

    #[getset(get = "pub")]
    #[builder(setter(into))]
    key_type: String,

    #[getset(get = "pub")]
    #[builder(setter(into))]
    value_type: String,

    #[getset(get = "pub")]
    #[builder(default)]
    is_readonly: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct EnumMember {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    initializer: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,

    #[getset(get = "pub")]
    #[builder(default)]
    line: u32,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct Parameter {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    ty: Option<String>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    initializer: Option<String>,

    #[getset(get = "pub")]
    #[builder(default)]
    has_question_token: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_rest: bool,

    #[getset(get = "pub")]
    #[builder(default)]
    is_readonly: bool,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option))]
    scope: Option<Scope>,

    #[getset(get = "pub")]
    #[builder(default)]
    annotations: Vec<Annotation>,
}

#[derive(Debug, Clone, PartialEq, Getters, TypedBuilder)]
pub struct TypeParameter {
    #[getset(get = "pub")]
    #[builder(setter(into))]
    name: String,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    constraint: Option<String>,

    #[getset(get = "pub")]
    #[builder(default, setter(strip_option, into))]
    default: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Public,
    Protected,
    Private,
}
