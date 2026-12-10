<?php

#[AllowDynamicProperties]
class SimpleXMLElement implements Traversable, ArrayAccess, Countable, Iterator, Stringable, RecursiveIterator
{
    /**
     * @throws Exception
     */
    public function __construct(
        string $data,
        int $options = 0,
        bool $dataIsURL = false,
        string $namespaceOrPrefix = '',
        bool $isPrefix = false,
    ) {}

    public function __get(string $name): static {}

    public function __set(string $name, string|int|float|bool|null|SimpleXMLElement $value): void {}

    public function __isset(string $name): bool {}

    public function __unset(string $name): void {}

    /** @tentative-return-type */
    public function asXML(?string $filename = null): string|bool {}

    /** @tentative-return-type */
    public function saveXML(?string $filename = null): string|bool {}

    /**
     * @return list<SimpleXMLElement>|false|null
     * @tentative-return-type
     */
    public function xpath(string $expression): array|false|null {}

    /** @tentative-return-type */
    public function registerXPathNamespace(string $prefix, string $namespace): bool {}

    /**
     * @return static|null
     * @tentative-return-type
     */
    public function attributes(?string $namespaceOrPrefix = null, bool $isPrefix = false): ?SimpleXMLElement {}

    /**
     * @return static|null
     * @tentative-return-type
     */
    public function children(?string $namespaceOrPrefix = null, bool $isPrefix = false): ?SimpleXMLElement {}

    /**
     * @return array<string, string>
     * @tentative-return-type
     */
    public function getNamespaces(bool $recursive = false): array {}

    /**
     * @return array<string, string>|false
     * @tentative-return-type
     */
    public function getDocNamespaces(bool $recursive = false, bool $fromRoot = true): array|false {}

    /** @tentative-return-type */
    public function getName(): string {}

    /**
     * @return static|null
     * @tentative-return-type
     */
    public function addChild(string $qualifiedName, ?string $value = null, ?string $namespace = null): ?SimpleXMLElement {}

    /** @tentative-return-type */
    public function addAttribute(string $qualifiedName, string $value, ?string $namespace = null): void {}

    public function __toString(): string {}

    #[Mago\AvailableSince(80300)]
    #[Mago\AvailableUntil(80599)]
    public function __debugInfo(): ?array {}

    #[Mago\AvailableSince(80600)]
    public function __debugInfo(): array {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function count(): int {}

    /**
     * @param string|int $offset
     *
     * @return bool
     */
    public function offsetExists($offset) {}

    /**
     * @param string|int $offset
     *
     * @return static|null
     */
    public function offsetGet($offset) {}

    /**
     * @param string|int $offset
     *
     * @param mixed $value
     */
    public function offsetSet($offset, $value) {}

    /**
     * @param string|int $offset
     *
     * @return void
     */
    public function offsetUnset($offset) {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}

    /**
     * @return static
     * @tentative-return-type
     */
    public function current(): SimpleXMLElement {}

    /** @tentative-return-type */
    public function key(): string {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function hasChildren(): bool {}

    /** @tentative-return-type */
    public function getChildren(): ?SimpleXMLElement {}
}

class SimpleXMLIterator extends SimpleXMLElement implements RecursiveIterator, Countable, Stringable
{
    /**
     * @return void
     * @tentative-return-type
     */
    public function rewind(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function valid(): bool {}

    /**
     * @return static|null
     * @tentative-return-type
     */
    public function current(): SimpleXMLElement {}

    /**
     * @return string|false
     * @tentative-return-type
     */
    public function key(): string {}

    /**
     * @return void
     * @tentative-return-type
     */
    public function next(): void {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function hasChildren(): bool {}

    /**
     * @return SimpleXMLIterator
     * @tentative-return-type
     */
    public function getChildren(): null|SimpleXMLElement {}

    /**
     * @return string
     */
    public function __toString() {}

    /** @tentative-return-type */
    public function count(): int {}
}

/**
 * @template T of SimpleXMLElement
 *
 * @param class-string<T>|null $class_name
 *
 * @return T|false
 */
function simplexml_load_file(
    string $filename,
    ?string $class_name = SimpleXMLElement::class,
    int $options = 0,
    string $namespace_or_prefix = '',
    bool $is_prefix = false,
): SimpleXMLElement|false {}

/**
 * @template T of SimpleXMLElement
 *
 * @param class-string<T>|null $class_name
 *
 * @return T|false
 */
function simplexml_load_string(
    string $data,
    ?string $class_name = SimpleXMLElement::class,
    int $options = 0,
    string $namespace_or_prefix = '',
    bool $is_prefix = false,
): SimpleXMLElement|false {}

/**
 * @template T of SimpleXMLElement
 *
 * @param class-string<T>|null $class_name
 *
 * @return T|null
 */
#[Mago\AvailableUntil(80399)]
function simplexml_import_dom(DOMNode|SimpleXMLElement $node, ?string $class_name = SimpleXMLElement::class): ?SimpleXMLElement {}

/**
 * @template T of SimpleXMLElement
 *
 * @param class-string<T>|null $class_name
 *
 * @return T|null
 */
#[Mago\AvailableSince(80400)]
function simplexml_import_dom(object $node, ?string $class_name = SimpleXMLElement::class): ?SimpleXMLElement {}
