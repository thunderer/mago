use std::ops::Deref;

use mago_codex::metadata::CodebaseMetadata;
use mago_codex::metadata::class_like::ClassLikeMetadata;
use mago_codex::metadata::constant::ConstantMetadata;
use mago_codex::metadata::function_like::FunctionLikeMetadata;
use mago_codex::populator::populate_codebase_entries;
use mago_codex::signature::FileSignature;
use mago_codex::symbol::SymbolIdentifier;
use mago_database::file::FileId;
use mago_reporting::Issue;
use mago_word::Word;
use mago_word::WordSet;

use crate::impact::is_synthetic;

/// A populated codebase in which one file has the declarations of a mutant.
///
/// While the swap lives, the codebase is equal to the one that a build of the mutated project makes. When it goes out
/// of scope, also through a panic or an early return, the codebase is equal to the one before the swap.
#[derive(Debug)]
pub(crate) struct Swap<'codebase> {
    codebase: &'codebase mut CodebaseMetadata,
    /// The original declarations of the file.
    scan: &'codebase CodebaseMetadata,
    /// The entries that the swap took out of the codebase.
    original: Entries,
    /// The names of the entries that it put into the codebase.
    class_likes: WordSet,
    function_likes: Vec<SymbolIdentifier>,
    constants: Vec<Word>,
}

#[derive(Debug, Default)]
struct Entries {
    class_likes: Vec<(Word, Box<ClassLikeMetadata>)>,
    function_likes: Vec<(SymbolIdentifier, Box<FunctionLikeMetadata>)>,
    constants: Vec<(Word, ConstantMetadata)>,
    signatures: Vec<(FileId, Option<FileSignature>)>,
}

impl<'codebase> Swap<'codebase> {
    /// Replaces the declarations of a file, and populates them and the descendants of its classes again.
    ///
    /// `merged` is the project before its inheritance is resolved. The scans need the same classes, ancestors, types,
    /// and aliases, and no other file can have a declaration of the same kind and name.
    pub fn new(
        codebase: &'codebase mut CodebaseMetadata,
        merged: &CodebaseMetadata,
        original: &'codebase CodebaseMetadata,
        mutated: CodebaseMetadata,
    ) -> Self {
        let descendants = get_descendants(codebase, original.class_likes.keys().copied());
        let mut swap = Self {
            codebase,
            scan: original,
            original: Entries::default(),
            class_likes: WordSet::default(),
            function_likes: Vec::new(),
            constants: Vec::new(),
        };

        swap.remove(original);
        swap.insert(mutated);
        for name in descendants {
            if !original.class_likes.contains_key(&name) {
                swap.reset_class_like(name, merged);
            }
        }

        populate_codebase_entries(swap.codebase, &swap.class_likes, &swap.function_likes, &swap.constants);

        swap
    }

    /// Takes the issues of the new declarations that belong to a host file.
    pub fn take_issues(&mut self) -> Vec<Issue> {
        let mut issues = Vec::new();
        for name in &self.class_likes {
            if let Some(metadata) = self.codebase.class_likes.get_mut(name)
                && metadata.flags.is_user_defined()
            {
                issues.extend(metadata.take_issues());
            }
        }

        for key in &self.function_likes {
            if let Some(metadata) = self.codebase.function_likes.get_mut(key)
                && metadata.flags.is_user_defined()
            {
                issues.extend(metadata.take_issues());
            }
        }

        for name in &self.constants {
            if let Some(metadata) = self.codebase.constants.get_mut(name)
                && metadata.flags.is_user_defined()
            {
                issues.extend(metadata.take_issues());
            }
        }

        issues
    }

    fn remove(&mut self, scan: &CodebaseMetadata) {
        for &name in scan.class_likes.keys() {
            if let Some(metadata) = self.codebase.class_likes.remove(&name) {
                if is_synthetic(name) {
                    unlink(self.codebase, name, &metadata);
                }

                self.original.class_likes.push((name, metadata));
            }
        }

        for &key in scan.function_likes.keys() {
            self.original.function_likes.extend(self.codebase.function_likes.remove(&key).map(|entry| (key, entry)));
        }

        for &name in scan.constants.keys() {
            self.original.constants.extend(self.codebase.constants.remove(&name).map(|entry| (name, entry)));
        }
    }

    fn insert(&mut self, scan: CodebaseMetadata) {
        self.codebase.move_class_like_alias_declarations(&scan);
        self.class_likes.extend(scan.class_likes.keys().copied());
        self.function_likes.extend(scan.function_likes.keys().copied());
        self.constants.extend(scan.constants.keys().copied());

        for (name, metadata) in &scan.class_likes {
            if is_synthetic(*name) {
                self.codebase.symbols.add_symbol_name(*name, metadata.kind);
            }
        }

        self.codebase.class_likes.extend(scan.class_likes);
        self.codebase.function_likes.extend(scan.function_likes);
        self.codebase.constants.extend(scan.constants);
        for (name, original) in &self.original.class_likes {
            if let Some(metadata) = self.codebase.class_likes.get_mut(name) {
                metadata.aliases.clone_from(&original.aliases);
            }
        }

        for (file_id, signature) in scan.file_signatures {
            self.original.signatures.push((file_id, self.codebase.file_signatures.insert(file_id, signature)));
        }
    }

    /// Puts a class-like of another file and its methods back to their state before their inheritance is resolved.
    fn reset_class_like(&mut self, name: Word, merged: &CodebaseMetadata) {
        let Some(metadata) = merged.class_likes.get(&name) else {
            return;
        };

        self.class_likes.insert(name);
        if let Some(original) = self.codebase.class_likes.insert(name, metadata.clone()) {
            if let Some(metadata) = self.codebase.class_likes.get_mut(&name) {
                metadata.aliases.clone_from(&original.aliases);
            }

            self.original.class_likes.push((name, original));
        }

        let methods: WordSet = metadata
            .methods
            .iter()
            .chain(&metadata.pseudo_methods)
            .chain(&metadata.static_pseudo_methods)
            .copied()
            .collect();
        for method in methods {
            let key = (name, method);
            if let Some(metadata) = merged.function_likes.get(&key) {
                self.function_likes.push(key);
                let original = self.codebase.function_likes.insert(key, metadata.clone());
                self.original.function_likes.extend(original.map(|original| (key, original)));
            }
        }
    }
}

impl Deref for Swap<'_> {
    type Target = CodebaseMetadata;

    fn deref(&self) -> &Self::Target {
        self.codebase
    }
}

impl Drop for Swap<'_> {
    fn drop(&mut self) {
        for name in &self.class_likes {
            if let Some(metadata) = self.codebase.class_likes.remove(name)
                && is_synthetic(*name)
            {
                unlink(self.codebase, *name, &metadata);
            }
        }

        for key in &self.function_likes {
            self.codebase.function_likes.remove(key);
        }

        for name in &self.constants {
            self.codebase.constants.remove(name);
        }

        self.codebase.move_class_like_alias_declarations(self.scan);
        let Entries { class_likes, function_likes, constants, signatures } = std::mem::take(&mut self.original);
        let synthetic: Vec<Word> =
            class_likes.iter().map(|(name, _)| *name).filter(|name| is_synthetic(*name)).collect();
        self.codebase.class_likes.extend(class_likes);
        self.codebase.function_likes.extend(function_likes);
        self.codebase.constants.extend(constants);
        for name in synthetic {
            link(self.codebase, name);
        }

        for (file_id, signature) in signatures {
            match signature {
                Some(signature) => self.codebase.file_signatures.insert(file_id, signature),
                None => self.codebase.file_signatures.remove(&file_id),
            };
        }
    }
}

/// Returns the class-likes that inherit from one of the given ones, at any distance.
pub(crate) fn get_descendants(codebase: &CodebaseMetadata, class_likes: impl IntoIterator<Item = Word>) -> WordSet {
    let mut descendants = WordSet::default();
    let mut queue: Vec<Word> = class_likes.into_iter().collect();
    while let Some(name) = queue.pop() {
        for descendant in codebase.all_class_like_descendants.get(&name).into_iter().flatten() {
            if descendants.insert(*descendant) {
                queue.push(*descendant);
            }
        }
    }

    descendants
}

/// Adds an anonymous class to the symbols and to the descendants of its ancestors.
fn link(codebase: &mut CodebaseMetadata, name: Word) {
    let Some(metadata) = codebase.class_likes.get(&name) else {
        return;
    };

    let (direct, all) = get_ancestors(metadata);
    codebase.symbols.add_symbol_name(name, metadata.kind);
    for ancestor in all {
        codebase.all_class_like_descendants.entry(ancestor).or_default().insert(name);
    }

    for &parent in &direct {
        codebase.direct_classlike_descendants.entry(parent).or_default().insert(name);
    }

    refresh_children(codebase, &direct);
}

/// Removes an anonymous class from the symbols and from the descendants of its ancestors.
fn unlink(codebase: &mut CodebaseMetadata, name: Word, metadata: &ClassLikeMetadata) {
    let (direct, all) = get_ancestors(metadata);
    codebase.symbols.remove(name);
    for (map, ancestors) in
        [(&mut codebase.all_class_like_descendants, &all), (&mut codebase.direct_classlike_descendants, &direct)]
    {
        for ancestor in ancestors {
            if let Some(descendants) = map.get_mut(ancestor) {
                descendants.remove(&name);
                if descendants.is_empty() {
                    map.remove(ancestor);
                }
            }
        }
    }

    refresh_children(codebase, &direct);
}

fn refresh_children(codebase: &mut CodebaseMetadata, parents: &[Word]) {
    for parent in parents {
        if let Some(metadata) = codebase.class_likes.get_mut(parent) {
            metadata.child_class_likes = codebase.direct_classlike_descendants.get(parent).cloned();
        }
    }
}

/// Returns the parents of a class-like, and all its ancestors with its traits.
fn get_ancestors(metadata: &ClassLikeMetadata) -> (Vec<Word>, Vec<Word>) {
    let direct = metadata.direct_parent_interfaces.iter().copied().chain(metadata.direct_parent_class).collect();
    let all = metadata
        .all_parent_interfaces
        .iter()
        .chain(&metadata.all_parent_classes)
        .chain(&metadata.used_traits)
        .copied()
        .collect();

    (direct, all)
}
