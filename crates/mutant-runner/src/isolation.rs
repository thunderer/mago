use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;

use serde::Deserialize;

use mago_allocator::LocalArena;
use mago_database::file::File;
use mago_names::ResolvedNames;
use mago_names::resolver::NameResolver;
use mago_span::HasPosition;
use mago_syntax::cst::Access;
use mago_syntax::cst::Call;
use mago_syntax::cst::ClassLikeConstantSelector;
use mago_syntax::cst::ClassLikeMember;
use mago_syntax::cst::ClassLikeMemberSelector;
use mago_syntax::cst::CompositeString;
use mago_syntax::cst::Construct;
use mago_syntax::cst::Expression;
use mago_syntax::cst::Extends;
use mago_syntax::cst::Identifier;
use mago_syntax::cst::Node;
use mago_syntax::cst::Statement;
use mago_syntax::cst::TraitUseSpecification;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;

use crate::isolated_functions::CALLBACK_FUNCTIONS;
use crate::isolated_functions::CLASSES;
use crate::isolated_functions::CONSTANT_PREFIXES;
use crate::isolated_functions::FUNCTIONS;

const SUPERGLOBALS: [&[u8]; 9] =
    [b"$GLOBALS", b"$_SERVER", b"$_GET", b"$_POST", b"$_FILES", b"$_COOKIE", b"$_SESSION", b"$_REQUEST", b"$_ENV"];

/// The methods that PHP can call although no code names them.
const IMPLICIT_METHODS: [&str; 29] = [
    "__construct",
    "__destruct",
    "__call",
    "__callstatic",
    "__get",
    "__set",
    "__isset",
    "__unset",
    "__tostring",
    "__invoke",
    "__clone",
    "__serialize",
    "__unserialize",
    "__sleep",
    "__wakeup",
    "__set_state",
    "__debuginfo",
    "getiterator",
    "current",
    "key",
    "next",
    "rewind",
    "valid",
    "count",
    "offsetget",
    "offsetset",
    "offsetexists",
    "offsetunset",
    "jsonserialize",
];

/// The name of the hooks of the properties of a class, which no method can have.
const HOOKS: &str = "{hooks}";

/// The start of the names that this check gives to classes without a name.
const ANONYMOUS_CLASS: &str = "class@";

/// The attribute of PHPUnit that calls a closure for the data of a test. PHPUnit does not report this call.
const CLOSURE_ATTRIBUTE: &[u8] = b"DataProviderClosure";

/// The PHP code that ran in a process since it started.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Deserialize)]
pub(crate) struct ExecutedCode {
    /// The files that PHP has loaded since then.
    pub(crate) files: Vec<PathBuf>,
    /// The methods that were called, as `Class::method`.
    pub(crate) methods: Vec<String>,
    /// The names of all classes, interfaces, traits, and enums of the process. The code of another class cannot have run.
    pub(crate) classes: BTreeSet<String>,
}

/// Finds out if the state of a PHP process depends only on the code that it has executed, and if this code has changed
/// nothing outside the process.
///
/// The code can then run once for several processes that continue from a copy of the memory. The answer is yes only if all
/// code that can have run is known, and if it calls only functions of PHP that compute a value from their arguments.
#[derive(Debug, Default)]
pub(crate) struct IsolationCheck {
    files: Mutex<HashMap<PathBuf, Option<Arc<FileCode>>>>,
    results: Mutex<HashMap<ExecutedCode, Result<(), String>>>,
}

/// The parts of a file that PHP can execute.
#[derive(Debug, Default)]
struct FileCode {
    main: Body,
    /// The functions, by their name in lower case.
    functions: Vec<(String, Body)>,
    classes: Vec<ClassCode>,
}

#[derive(Debug, Default)]
struct ClassCode {
    /// The name in lower case.
    name: String,
    /// The parent class and the traits.
    ancestors: Vec<String>,
    /// The methods, by their name in lower case.
    methods: BTreeMap<String, Body>,
}

/// The calls in a function body or in the main part of a file.
#[derive(Debug, Default)]
struct Body {
    calls: Vec<Target>,
    /// The first part of the code whose effect is not known.
    obstacle: Option<String>,
}

/// Something that code uses by its name.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Target {
    /// The function with the first name, or else the one with the second name.
    Function(String, Option<String>),
    /// A method of an object of any class.
    Method(String),
    /// A method of the given class or of its ancestors.
    StaticMethod(String, String),
    /// A new object of the given class.
    Object(String),
    /// A constant or a property of a class.
    Class(String),
}

/// All code that is known in a process.
#[derive(Debug)]
struct Code<'code> {
    /// The names of the functions whose code is not known.
    earlier_functions: &'code BTreeSet<String>,
    /// The names of the declared classes, in lower case.
    declared_classes: BTreeSet<String>,
    functions: HashMap<&'code str, Vec<&'code Body>>,
    classes: HashMap<&'code str, Vec<&'code ClassCode>>,
    methods: HashMap<&'code str, Vec<&'code Body>>,
}

struct Collector<'file, 'arena> {
    names: &'file ResolvedNames<'arena>,
    code: FileCode,
}

impl IsolationCheck {
    /// Checks the code that has run in a process that has `earlier_functions` from other files, in lower case. The error is the
    /// reason for a negative answer.
    pub(crate) fn check(&self, code: &ExecutedCode, earlier_functions: &BTreeSet<String>) -> Result<(), String> {
        if let Some(result) = lock(&self.results).get(code) {
            return result.clone();
        }

        let result = self.check_code(code, earlier_functions);
        lock(&self.results).insert(code.clone(), result.clone());

        result
    }

    fn check_code(&self, code: &ExecutedCode, earlier_functions: &BTreeSet<String>) -> Result<(), String> {
        let mut files = Vec::with_capacity(code.files.len());
        for path in &code.files {
            files.push(self.get_file(path).ok_or_else(|| format!("`{}` cannot be read", path.display()))?);
        }

        let declared_classes = code.classes.iter().map(|class| class.to_ascii_lowercase()).collect();
        let known = Code::new(&files, earlier_functions, declared_classes);
        let mut targets = Vec::new();
        for (file, path) in files.iter().zip(&code.files) {
            targets.extend(file.main.get_calls().map_err(|obstacle| format!("{obstacle} in `{}`", path.display()))?);
        }

        for method in &code.methods {
            let (class, method) = method.split_once("::").ok_or_else(|| format!("`{method}` is not a method"))?;

            targets.push(Target::StaticMethod(class.to_ascii_lowercase(), method.to_ascii_lowercase()));
        }

        let mut seen = BTreeSet::new();
        while let Some(target) = targets.pop() {
            if seen.insert(target.clone()) {
                for body in known.find(&target)? {
                    targets.extend(body.get_calls().map_err(|obstacle| format!("{obstacle} in {target}"))?);
                }
            }
        }

        Ok(())
    }

    fn get_file(&self, path: &Path) -> Option<Arc<FileCode>> {
        if let Some(code) = lock(&self.files).get(path) {
            return code.clone();
        }

        let code = std::fs::read(path).ok().map(|contents| Arc::new(FileCode::parse(contents)));
        lock(&self.files).insert(path.to_path_buf(), code.clone());

        code
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Function(name, fallback) => write!(f, "`{}()`", fallback.as_ref().unwrap_or(name)),
            Self::Method(name) => write!(f, "`->{name}()`"),
            Self::StaticMethod(class, name) => write!(f, "`{class}::{name}()`"),
            Self::Object(class) => write!(f, "`new {class}`"),
            Self::Class(class) => write!(f, "`{class}`"),
        }
    }
}

impl FileCode {
    fn parse(contents: Vec<u8>) -> Self {
        let has_closures = contents.windows(CLOSURE_ATTRIBUTE.len()).any(|part| part == CLOSURE_ATTRIBUTE);
        let arena = LocalArena::new();
        let file = File::ephemeral(b"code.php".as_slice().into(), contents.into());
        let program = parse_file_with_settings(&arena, &file, ParserSettings::default());
        let names = NameResolver::new(&arena).resolve(program);
        let mut collector = Collector { names: &names, code: Self::default() };
        let mut main = Body::default();
        if program.has_errors() {
            main.add_obstacle("a syntax error");
        }

        if has_closures {
            main.add_obstacle("a closure for the data of a test");
        }

        collector.add(Node::Program(program), None, &mut main);

        if let Some(obstacle) = collector.code.main.obstacle.take() {
            main.add_obstacle(&obstacle);
        }

        Self { main, ..collector.code }
    }
}

impl Body {
    fn get_calls(&self) -> Result<impl Iterator<Item = Target> + '_, &str> {
        match &self.obstacle {
            Some(obstacle) => Err(obstacle),
            None => Ok(self.calls.iter().cloned()),
        }
    }

    fn add_obstacle(&mut self, obstacle: &str) {
        self.obstacle.get_or_insert_with(|| obstacle.to_string());
    }
}

impl<'code> Code<'code> {
    fn new(
        files: &'code [Arc<FileCode>],
        earlier_functions: &'code BTreeSet<String>,
        declared_classes: BTreeSet<String>,
    ) -> Self {
        let mut code = Self {
            earlier_functions,
            declared_classes,
            functions: HashMap::new(),
            classes: HashMap::new(),
            methods: HashMap::new(),
        };
        for file in files {
            for (name, body) in &file.functions {
                code.functions.entry(name).or_default().push(body);
            }

            for class in &file.classes {
                code.classes.entry(&class.name).or_default().push(class);
                for (name, body) in &class.methods {
                    code.methods.entry(name).or_default().push(body);
                }
            }
        }

        code
    }

    /// Returns the code that PHP can execute when it uses a target.
    fn find(&self, target: &Target) -> Result<Vec<&'code Body>, String> {
        let unknown = || format!("{target} is not known");
        if let Target::StaticMethod(class, _) | Target::Object(class) | Target::Class(class) = target
            && !class.starts_with(ANONYMOUS_CLASS)
            && !self.declared_classes.contains(class)
        {
            return Ok(Vec::new());
        }

        match target {
            Target::Function(name, fallback) => {
                for name in std::iter::once(name).chain(fallback) {
                    if let Some(bodies) = self.functions.get(name.as_str()) {
                        return Ok(bodies.clone());
                    }

                    if self.earlier_functions.contains(name) {
                        return Err(unknown());
                    }
                }

                let name = fallback.as_ref().unwrap_or(name);
                if FUNCTIONS.binary_search(&name.as_str()).is_ok() { Ok(Vec::new()) } else { Err(unknown()) }
            }
            Target::Method(name) => self.methods.get(name.as_str()).cloned().ok_or_else(unknown),
            Target::StaticMethod(class, name) => {
                if self.has_method(class, name)? {
                    Ok(self.methods[name.as_str()].clone())
                } else {
                    Err(unknown())
                }
            }
            Target::Object(class) => {
                if is_known_class(class) {
                    return Ok(Vec::new());
                }

                let methods = IMPLICIT_METHODS.iter().chain(std::iter::once(&HOOKS));
                let classes = self.get_ancestry(class)?;

                Ok(methods.flat_map(|&name| classes.iter().filter_map(move |class| class.methods.get(name))).collect())
            }
            Target::Class(class) => {
                if self.classes.contains_key(class.as_str()) {
                    Ok(Vec::new())
                } else {
                    Err(unknown())
                }
            }
        }
    }

    /// Checks if a class has or inherits a method. The parent class comes after the traits, and only if none has it.
    fn has_method(&self, class: &str, method: &str) -> Result<bool, String> {
        let Some(classes) = self.classes.get(class) else {
            return Err(format!("the class `{class}` is not known"));
        };

        for class in classes {
            if class.methods.contains_key(method) {
                continue;
            }

            let mut is_inherited = false;
            for ancestor in class.ancestors.iter().rev() {
                if ancestor != &class.name && self.has_method(ancestor, method)? {
                    is_inherited = true;

                    break;
                }
            }

            if !is_inherited {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Returns a class with its parent classes and all traits, without the known classes of PHP.
    fn get_ancestry(&self, class: &str) -> Result<Vec<&'code ClassCode>, String> {
        let mut ancestry = Vec::new();
        let mut names = vec![class];
        let mut seen = BTreeSet::new();
        while let Some(name) = names.pop() {
            if !seen.insert(name) || is_known_class(name) {
                continue;
            }

            let Some(classes) = self.classes.get(name) else {
                return Err(format!("the class `{name}` is not known"));
            };

            for &class in classes {
                names.extend(class.ancestors.iter().map(String::as_str));
                ancestry.push(class);
            }
        }

        Ok(ancestry)
    }
}

impl<'arena> Collector<'_, 'arena> {
    /// Adds the code of a node and its children to `body`. The functions and classes in it have their own bodies.
    fn add(&mut self, node: Node<'_, 'arena>, class: Option<&ClassCode>, body: &mut Body) {
        match node {
            Node::AttributeList(_) | Node::Hint(_) | Node::Use(_) => return,
            Node::Function(function) => {
                let mut code = Body::default();
                node.visit_children(|child| self.add(child, None, &mut code));
                let name = self.get_declared_name(&function.name.span, function.name.value);
                self.code.functions.push((name, code));

                return;
            }
            Node::Class(declaration) => {
                let name = self.get_declared_name(&declaration.name.span, declaration.name.value);

                return self.add_class(name, declaration.extends.as_ref(), declaration.members.as_slice());
            }
            Node::Trait(declaration) => {
                let name = self.get_declared_name(&declaration.name.span, declaration.name.value);

                return self.add_class(name, None, declaration.members.as_slice());
            }
            Node::Enum(declaration) => {
                let name = self.get_declared_name(&declaration.name.span, declaration.name.value);

                return self.add_class(name, None, declaration.members.as_slice());
            }
            Node::Interface(declaration) => {
                let name = self.get_declared_name(&declaration.name.span, declaration.name.value);

                return self.add_class(name, None, declaration.members.as_slice());
            }
            Node::AnonymousClass(declaration) => {
                let name = format!("{ANONYMOUS_CLASS}{}", declaration.new.position().offset);
                if let Some(arguments) = &declaration.argument_list {
                    self.add(Node::PartialArgumentList(arguments), class, body);
                }

                body.calls.push(Target::Object(name.clone()));

                return self.add_class(name, declaration.extends.as_ref(), declaration.members.as_slice());
            }
            Node::IndirectVariable(_) | Node::NestedVariable(_) => body.add_obstacle("a variable variable"),
            Node::DirectVariable(variable) if SUPERGLOBALS.contains(&variable.name) => {
                body.add_obstacle(&format!("`{}`", String::from_utf8_lossy(variable.name)));
            }
            Node::Statement(statement) => add_statement(statement, body),
            Node::Expression(expression) => self.add_expression(expression, class, body),
            _ => {}
        }

        node.visit_children(|child| self.add(child, class, body));
    }

    fn add_class(&mut self, name: String, extends: Option<&Extends<'arena>>, members: &[ClassLikeMember<'arena>]) {
        let parents = extends.into_iter().flat_map(|extends| extends.types.iter());
        let traits = members.iter().flat_map(|member| match member {
            ClassLikeMember::TraitUse(r#use) => r#use.trait_names.as_slice(),
            _ => &[],
        });
        let mut class = ClassCode {
            name,
            ancestors: parents.chain(traits).map(|name| self.get_class_name(name)).collect(),
            methods: BTreeMap::new(),
        };
        let mut hooks = Body::default();
        for member in members {
            match member {
                ClassLikeMember::Method(method) => {
                    let mut code = Body::default();
                    Node::Method(method).visit_children(|child| self.add(child, Some(&class), &mut code));
                    class.methods.insert(String::from_utf8_lossy(method.name.value).to_ascii_lowercase(), code);
                }
                ClassLikeMember::Property(property) => self.add(Node::Property(property), Some(&class), &mut hooks),
                ClassLikeMember::TraitUse(r#use)
                    if matches!(r#use.specification, TraitUseSpecification::Concrete(_)) =>
                {
                    self.code.main.add_obstacle("a trait with other names");
                }
                _ => {}
            }
        }

        class.methods.insert(HOOKS.to_string(), hooks);
        self.code.classes.push(class);
    }

    fn add_expression(&self, expression: &Expression<'arena>, class: Option<&ClassCode>, body: &mut Body) {
        match expression {
            Expression::Binary(_)
            | Expression::UnaryPrefix(_)
            | Expression::UnaryPostfix(_)
            | Expression::Parenthesized(_)
            | Expression::Literal(_)
            | Expression::Assignment(_)
            | Expression::Conditional(_)
            | Expression::Array(_)
            | Expression::LegacyArray(_)
            | Expression::List(_)
            | Expression::ArrayAccess(_)
            | Expression::ArrayAppend(_)
            | Expression::AnonymousClass(_)
            | Expression::Closure(_)
            | Expression::ArrowFunction(_)
            | Expression::Variable(_)
            | Expression::Identifier(_)
            | Expression::Match(_)
            | Expression::Yield(_)
            | Expression::Throw(_)
            | Expression::Clone(_)
            | Expression::Parent(_)
            | Expression::Static(_)
            | Expression::Self_(_)
            | Expression::MagicConstant(_) => {}
            Expression::CompositeString(CompositeString::Interpolated(_) | CompositeString::Document(_)) => {}
            Expression::Construct(
                Construct::Isset(_)
                | Construct::Empty(_)
                | Construct::Include(_)
                | Construct::IncludeOnce(_)
                | Construct::Require(_)
                | Construct::RequireOnce(_),
            ) => {}
            Expression::ConstantAccess(access) => {
                let name = String::from_utf8_lossy(access.name.last_segment()).to_ascii_uppercase();
                if !CONSTANT_PREFIXES.iter().any(|prefix| name.starts_with(prefix)) {
                    body.add_obstacle(&format!("the constant `{name}`"));
                }
            }
            Expression::Access(Access::Property(_) | Access::NullSafeProperty(_)) => {}
            Expression::Access(Access::StaticProperty(access)) => {
                self.add_class_use(access.class, class, body, Target::Class);
            }
            Expression::Access(Access::ClassConstant(access)) => match access.constant {
                ClassLikeConstantSelector::Identifier(constant) if constant.value.eq_ignore_ascii_case(b"class") => {}
                ClassLikeConstantSelector::Identifier(_) => {
                    self.add_class_use(access.class, class, body, Target::Class);
                }
                _ => body.add_obstacle("a class constant without a fixed name"),
            },
            Expression::Instantiation(instantiation) => match instantiation.class {
                Expression::AnonymousClass(_) => {}
                Expression::Static(_) => body.add_obstacle("`new static`"),
                expression => self.add_class_use(expression, class, body, Target::Object),
            },
            Expression::Call(call) => self.add_call(call, class, body),
            _ => body.add_obstacle("an expression with an unknown effect"),
        }
    }

    fn add_call(&self, call: &Call<'arena>, class: Option<&ClassCode>, body: &mut Body) {
        let method = match call {
            Call::Function(call) => {
                let Expression::Identifier(identifier) = call.function else {
                    return body.add_obstacle("a function without a fixed name");
                };
                let name = self.get_function(identifier);
                let simple_name = match &name {
                    Target::Function(name, fallback) => fallback.as_deref().unwrap_or(name),
                    _ => "",
                };
                if CALLBACK_FUNCTIONS.contains(&simple_name)
                    && !call.argument_list.arguments.iter().any(|argument| {
                        matches!(argument.value(), Expression::Closure(_) | Expression::ArrowFunction(_))
                    })
                {
                    body.add_obstacle("a callback without fixed code");
                }

                return body.calls.push(name);
            }
            Call::Method(call) => &call.method,
            Call::NullSafeMethod(call) => &call.method,
            Call::StaticMethod(call) => &call.method,
        };
        let ClassLikeMemberSelector::Identifier(method) = method else {
            return body.add_obstacle("a method without a fixed name");
        };

        let method = String::from_utf8_lossy(method.value).to_ascii_lowercase();
        match call {
            Call::StaticMethod(call) => {
                self.add_class_use(call.class, class, body, |class| Target::StaticMethod(class, method));
            }
            _ => body.calls.push(Target::Method(method)),
        }
    }

    fn add_class_use(
        &self,
        expression: &Expression<'arena>,
        class: Option<&ClassCode>,
        body: &mut Body,
        create: impl FnOnce(String) -> Target,
    ) {
        match (expression, class) {
            (Expression::Identifier(identifier), _) => body.calls.push(create(self.get_class_name(identifier))),
            (Expression::Self_(_) | Expression::Static(_), Some(class)) => {
                body.calls.push(create(class.name.clone()));
            }
            (Expression::Parent(_), Some(class)) if !class.ancestors.is_empty() => {
                body.calls.extend(class.ancestors.first().map(|parent| create(parent.clone())));
            }
            _ => body.add_obstacle("a class without a fixed name"),
        }
    }

    fn get_function(&self, identifier: &Identifier<'arena>) -> Target {
        let name = self.names.resolve(identifier).unwrap_or_else(|| identifier.value());
        let fallback = (identifier.is_local() && !self.names.is_imported(identifier))
            .then(|| normalize(identifier.last_segment()));

        Target::Function(normalize(name), fallback)
    }

    fn get_class_name(&self, identifier: &Identifier<'arena>) -> String {
        normalize(self.names.resolve(identifier).unwrap_or_else(|| identifier.value()))
    }

    fn get_declared_name(&self, position: &impl HasPosition, name: &[u8]) -> String {
        normalize(self.names.resolve(position).unwrap_or(name))
    }
}

fn add_statement(statement: &Statement<'_>, body: &mut Body) {
    match statement {
        Statement::OpeningTag(_)
        | Statement::Namespace(_)
        | Statement::Use(_)
        | Statement::Class(_)
        | Statement::Interface(_)
        | Statement::Trait(_)
        | Statement::Enum(_)
        | Statement::Block(_)
        | Statement::Constant(_)
        | Statement::Function(_)
        | Statement::Declare(_)
        | Statement::Goto(_)
        | Statement::Label(_)
        | Statement::Try(_)
        | Statement::Foreach(_)
        | Statement::For(_)
        | Statement::While(_)
        | Statement::DoWhile(_)
        | Statement::Continue(_)
        | Statement::Break(_)
        | Statement::Switch(_)
        | Statement::If(_)
        | Statement::Return(_)
        | Statement::Expression(_)
        | Statement::Static(_)
        | Statement::Unset(_)
        | Statement::Noop(_) => {}
        _ => body.add_obstacle("a statement with an unknown effect"),
    }
}

fn is_known_class(name: &str) -> bool {
    CLASSES.contains(&name)
}

fn normalize(name: &[u8]) -> String {
    String::from_utf8_lossy(name.strip_prefix(b"\\").unwrap_or(name)).to_ascii_lowercase()
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use pretty_assertions::assert_eq;
    use tempfile::TempDir;

    use crate::isolated_functions::FUNCTIONS;
    use crate::isolation::ExecutedCode;
    use crate::isolation::IsolationCheck;

    const CLASSES: [&str; 13] = [
        "T",
        "P",
        "A",
        "B",
        "DateTime",
        "App\\T",
        "App\\P",
        "App\\A",
        "App\\B",
        "App\\Test",
        "App\\Other",
        "Foo\\Bar",
        "App\\C",
    ];

    fn check(files: &[&str], methods: &[&str]) -> Result<(), String> {
        check_with_classes(files, methods, &CLASSES)
    }

    fn write_code(files: &[&str], methods: &[&str], classes: &[&str]) -> (TempDir, ExecutedCode) {
        let directory = tempfile::tempdir().unwrap();
        let files: Vec<PathBuf> = files
            .iter()
            .enumerate()
            .map(|(index, code)| {
                let path = directory.path().join(format!("{index}.php"));
                std::fs::write(&path, format!("<?php {code}")).unwrap();

                path
            })
            .collect();
        let code = ExecutedCode {
            files,
            methods: methods.iter().map(ToString::to_string).collect(),
            classes: classes.iter().map(ToString::to_string).collect(),
        };

        (directory, code)
    }

    fn check_with_classes(files: &[&str], methods: &[&str], classes: &[&str]) -> Result<(), String> {
        let (_directory, code) = write_code(files, methods, classes);

        IsolationCheck::default().check(&code, &BTreeSet::from(["app\\strlen".to_string(), "mb_strlen".to_string()]))
    }

    #[track_caller]
    fn assert_isolated(files: &[&str], methods: &[&str]) {
        assert_eq!(check(files, methods), Ok(()));
    }

    #[track_caller]
    fn assert_not_isolated(files: &[&str], methods: &[&str], part: &str) {
        let reason = check(files, methods).unwrap_err();

        assert!(reason.contains(part), "{reason}");
    }

    #[test]
    fn the_functions_are_sorted() {
        assert!(FUNCTIONS.is_sorted());
    }

    #[test]
    fn declarations_are_isolated() {
        assert_isolated(
            &[
                "namespace App; use Foo\\Bar; const A = 1; interface I {} trait T { function f() { time(); } } class C extends Bar { use T; function g() { unlink('a'); } } function h() { exec('a'); }",
            ],
            &[],
        );
    }

    #[test]
    fn main_code_can_only_compute() {
        assert_isolated(
            &["require_once __DIR__ . '/../a.php'; class_alias('A', 'B'); if (!class_exists('A')) { class A {} }"],
            &[],
        );
        assert_not_isolated(&["touch('a');"], &[], "`touch()`");
        assert_not_isolated(&["echo 1;"], &[], "a statement");
        assert_not_isolated(&["class A {} ?> text"], &[], "a statement");
        assert_not_isolated(&["class A {"], &[], "a syntax error");
    }

    #[test]
    fn a_data_provider_with_values_is_isolated() {
        assert_isolated(
            &[
                "namespace App; class T extends Test { static function p() { $a = new A(1); yield 'x' => [$a, sprintf('%d', 1), fn() => 2, \\PHP_INT_MAX, B::class, A::X]; foreach ([1] as $b) { yield [$b, $a->get(), self::q()]; } } private static function q() { return array_map(static function ($x) { return $x; }, [1]); } function test() { sleep(1); } }",
                "namespace App; final class A extends P { const X = 1; function __construct(private int $a) { if ($a < 0) { throw new \\LogicException('a'); } } function get() { return $this->a; } }",
                "namespace App; abstract class P { function other() { return time(); } }",
            ],
            &["App\\T::p"],
        );
    }

    #[test]
    fn a_data_provider_with_an_unknown_effect_is_not_isolated() {
        for (body, part) in [
            ("return [[time()]];", "`time()`"),
            ("return [[new \\DateTime()]];", "`datetime`"),
            ("return [[random_int(1, 2)]];", "`random_int()`"),
            ("return [[getmypid()]];", "`getmypid()`"),
            ("return [[$_SERVER['REQUEST_TIME']]];", "`$_SERVER`"),
            ("return [[STDIN]];", "`STDIN`"),
            ("file_put_contents('a', 'b'); return [];", "`file_put_contents()`"),
            ("$f = 'time'; return [[$f()]];", "a function without a fixed name"),
            ("$f = 'time'; return [[(new A)->$f()]];", "a method without a fixed name"),
            ("$c = 'DateTime'; return [[new $c]];", "a class without a fixed name"),
            ("return [[array_map('time', [])]];", "a callback without fixed code"),
            ("return [[time(...)]];", "an expression with an unknown effect"),
            ("return [[`date`]];", "an expression with an unknown effect"),
            ("eval('a();'); return [];", "an expression with an unknown effect"),
            ("exit;", "an expression with an unknown effect"),
            ("global $x; return [[$x]];", "a statement with an unknown effect"),
            ("$a = 'GLOBALS'; return [[$$a]];", "a variable variable"),
            ("return [[Other::create()]];", "`app\\other`"),
            ("return [[new Other()]];", "`app\\other`"),
            ("return [[Other::$instance]];", "`app\\other`"),
            ("return [[new T('a')]];", "`app\\test`"),
            ("return [[strlen('a')]];", "`strlen()`"),
            ("return [[mb_strlen('a')]];", "`mb_strlen()`"),
            ("return [[$a->unknown()]];", "`->unknown()`"),
            ("return [[parent::p()]];", "`app\\test`"),
        ] {
            let code =
                format!("namespace App; class T extends Test {{ static function p() {{ {body} }} }} class A {{}}");

            assert_not_isolated(&[&code], &["App\\T::p"], part);
        }
    }

    #[test]
    fn a_new_object_can_run_code_that_no_call_names() {
        for class in [
            "class A { function __construct() { touch('a'); } }",
            "class A extends B {} class B { function __construct() { touch('a'); } }",
            "class A { use B; } trait B { function __destruct() { touch('a'); } }",
            "class A implements \\IteratorAggregate { function getIterator(): \\Iterator { touch('a'); } }",
            "class A { public int $a { get { touch('a'); return 1; } } }",
        ] {
            let test = "namespace App; class T { static function p() { return [[new A()]]; } }";

            assert_not_isolated(&[test, &format!("namespace App; {class}")], &["App\\T::p"], "`touch()`");
        }

        assert_not_isolated(
            &["class T { static function p() { return [[new class { function __get($a) { touch('a'); } }]]; } }"],
            &["T::p"],
            "`touch()`",
        );
    }

    #[test]
    fn a_method_can_have_another_body_in_each_class() {
        let code = "class T { static function p() { return [[(new A())->get()]]; } } class A { function get() {} } class B extends A { function get() { touch('a'); } }";

        assert_not_isolated(&[code], &["T::p"], "`touch()`");
    }

    #[test]
    fn an_inherited_data_provider_needs_known_code() {
        assert_isolated(&["class T extends P {} class P { static function p() { return []; } }"], &["T::p"]);
        assert_not_isolated(&["class T extends P {}"], &["T::p"], "`p`");
        assert_not_isolated(&["class T {}"], &["T::p"], "`t::p()`");
    }

    #[test]
    fn a_closure_for_the_data_of_a_test_is_not_isolated() {
        assert_not_isolated(
            &[
                "class T { #[\\PHPUnit\\Framework\\Attributes\\DataProviderClosure(static function () { return []; })] function test() {} }",
            ],
            &[],
            "a closure",
        );
    }

    #[test]
    fn the_code_of_a_class_that_is_not_declared_has_not_run() {
        let test = "class T { static function p() { A::load(); return [[new A(), A::X, new class {}]]; } }";
        let class =
            "class A { const X = 1; function __construct() { touch('a'); } static function load() { touch('a'); } }";

        assert_eq!(check_with_classes(&[test], &["T::p"], &["T"]), Ok(()));
        assert_eq!(check_with_classes(&[test, class], &["T::p"], &["T"]), Ok(()));
        assert_not_isolated(&[test], &["T::p"], "`a`");
        assert_not_isolated(&[test, class], &["T::p"], "`touch()`");

        let test =
            "class T { static function p() { return [[new class { function __construct() { touch('a'); } }]]; } }";
        assert!(check_with_classes(&[test], &["T::p"], &["T"]).unwrap_err().contains("`touch()`"));
    }
}
