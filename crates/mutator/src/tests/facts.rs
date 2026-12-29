use std::collections::HashMap;

use mago_php_version::PHPVersion;
use mago_span::Span;

use crate::facts::Callee;
use crate::facts::Facts;
use crate::facts::Kind;
use crate::facts::Parameter;
use crate::facts::Type;
use crate::tests::apply;
use crate::tests::generate_with_facts;
use crate::tests::registry_of;

/// Facts by the text of the code, and not by the place.
#[derive(Debug, Default)]
pub(crate) struct TextFacts {
    code: String,
    types: HashMap<&'static str, Type>,
    parameters: HashMap<&'static str, Vec<Parameter>>,
    parents: HashMap<&'static str, &'static str>,
    child_classes: HashMap<&'static str, bool>,
    plain: Vec<&'static str>,
    project_functions: Vec<&'static str>,
    docblock_types: Vec<&'static str>,
    php_version: Option<PHPVersion>,
}

impl TextFacts {
    pub(crate) fn with_type(mut self, expression: &'static str, kinds: &[Kind]) -> Self {
        self.types.insert(expression, Type::new(kinds.to_vec()));
        self
    }

    pub(crate) fn with_docblock_type(mut self, expression: &'static str, kinds: &[Kind]) -> Self {
        self.docblock_types.push(expression);
        self.with_type(expression, kinds)
    }

    pub(crate) fn with_project_function(mut self, name: &'static str) -> Self {
        self.project_functions.push(name);
        self
    }

    pub(crate) fn with_parameters(mut self, callee: &'static str, parameters: Vec<Parameter>) -> Self {
        self.parameters.insert(callee, parameters);
        self
    }

    pub(crate) fn with_parent(mut self, class: &'static str, parent: &'static str) -> Self {
        self.parents.insert(class, parent);
        self
    }

    /// Sets the classes whose files have only declarations.
    pub(crate) fn with_plain_files(mut self, classes: &[&'static str]) -> Self {
        self.plain.extend(classes);
        self
    }

    /// Sets the PHP version of the project. Without it, the version is the latest one.
    pub(crate) fn with_php_version(mut self, version: PHPVersion) -> Self {
        self.php_version = Some(version);
        self
    }

    pub(crate) fn with_child_class(mut self, class: &'static str, has_child_class: bool) -> Self {
        self.child_classes.insert(class, has_child_class);
        self
    }

    #[track_caller]
    pub(crate) fn assert_mutants(mut self, mutator: &str, code: &str, expected: &[&str]) {
        self.code = format!("<?php {code}");
        let expected: Vec<String> = expected.iter().map(|source| format!("<?php {source}")).collect();
        let php_version = self.php_version.unwrap_or(PHPVersion::LATEST);
        let result = generate_with_facts(&registry_of(&[mutator]), php_version, "test.php", &self.code, &self);

        assert_eq!(apply(&self.code, &result), expected);
        assert_eq!((result.dropped, result.dropped_by_semantics), (0, 0));
    }
}

impl Facts for TextFacts {
    fn get_type(&self, expression: Span) -> Option<Type> {
        let range = expression.start.offset as usize..expression.end.offset as usize;

        self.types.get(&self.code[range]).cloned()
    }

    fn is_type_from_docblock(&self, expression: Span) -> bool {
        let range = expression.start.offset as usize..expression.end.offset as usize;

        self.docblock_types.contains(&&self.code[range])
    }

    fn get_parameters(&self, callee: &Callee<'_>) -> Option<Vec<Parameter>> {
        let find = |name| self.parameters.get(std::str::from_utf8(name).ok()?).cloned();

        find(callee.name).or_else(|| find(callee.fallback))
    }

    fn is_built_in(&self, callee: &Callee<'_>) -> bool {
        let is_declared = |name: &[u8]| self.project_functions.iter().any(|function| function.as_bytes() == name);

        !is_declared(callee.name) && !is_declared(callee.fallback)
    }

    fn loads_only_declarations(&self, class: &[u8]) -> bool {
        self.plain.iter().any(|plain| plain.as_bytes() == class)
    }

    fn has_child_class(&self, class: &[u8]) -> Option<bool> {
        self.child_classes.get(std::str::from_utf8(class).ok()?).copied()
    }

    fn is_subclass(&self, class: &[u8], ancestor: &[u8]) -> bool {
        let get_parent = || self.parents.get(std::str::from_utf8(class).ok()?);

        class.eq_ignore_ascii_case(ancestor)
            || get_parent().is_some_and(|parent| self.is_subclass(parent.as_bytes(), ancestor))
    }
}

pub(crate) fn required(name: &str) -> Parameter {
    Parameter { name: name.as_bytes().to_vec(), is_variadic: false, is_by_reference: false, r#type: None }
}

pub(crate) fn facts() -> TextFacts {
    TextFacts::default()
}
