<?php

#[Mago\NotCloneable]
class XMLReader
{
    #[Mago\AvailableUntil(80399)]
    public const NONE = 0;

    #[Mago\AvailableSince(80400)]
    public const int NONE = 0;

    #[Mago\AvailableUntil(80399)]
    public const ELEMENT = 1;

    #[Mago\AvailableSince(80400)]
    public const int ELEMENT = 1;

    #[Mago\AvailableUntil(80399)]
    public const ATTRIBUTE = 2;

    #[Mago\AvailableSince(80400)]
    public const int ATTRIBUTE = 2;

    #[Mago\AvailableUntil(80399)]
    public const TEXT = 3;

    #[Mago\AvailableSince(80400)]
    public const int TEXT = 3;

    #[Mago\AvailableUntil(80399)]
    public const CDATA = 4;

    #[Mago\AvailableSince(80400)]
    public const int CDATA = 4;

    #[Mago\AvailableUntil(80399)]
    public const ENTITY_REF = 5;

    #[Mago\AvailableSince(80400)]
    public const int ENTITY_REF = 5;

    #[Mago\AvailableUntil(80399)]
    public const ENTITY = 6;

    #[Mago\AvailableSince(80400)]
    public const int ENTITY = 6;

    #[Mago\AvailableUntil(80399)]
    public const PI = 7;

    #[Mago\AvailableSince(80400)]
    public const int PI = 7;

    #[Mago\AvailableUntil(80399)]
    public const COMMENT = 8;

    #[Mago\AvailableSince(80400)]
    public const int COMMENT = 8;

    #[Mago\AvailableUntil(80399)]
    public const DOC = 9;

    #[Mago\AvailableSince(80400)]
    public const int DOC = 9;

    #[Mago\AvailableUntil(80399)]
    public const DOC_TYPE = 10;

    #[Mago\AvailableSince(80400)]
    public const int DOC_TYPE = 10;

    #[Mago\AvailableUntil(80399)]
    public const DOC_FRAGMENT = 11;

    #[Mago\AvailableSince(80400)]
    public const int DOC_FRAGMENT = 11;

    #[Mago\AvailableUntil(80399)]
    public const NOTATION = 12;

    #[Mago\AvailableSince(80400)]
    public const int NOTATION = 12;

    #[Mago\AvailableUntil(80399)]
    public const WHITESPACE = 13;

    #[Mago\AvailableSince(80400)]
    public const int WHITESPACE = 13;

    #[Mago\AvailableUntil(80399)]
    public const SIGNIFICANT_WHITESPACE = 14;

    #[Mago\AvailableSince(80400)]
    public const int SIGNIFICANT_WHITESPACE = 14;

    #[Mago\AvailableUntil(80399)]
    public const END_ELEMENT = 15;

    #[Mago\AvailableSince(80400)]
    public const int END_ELEMENT = 15;

    #[Mago\AvailableUntil(80399)]
    public const END_ENTITY = 16;

    #[Mago\AvailableSince(80400)]
    public const int END_ENTITY = 16;

    #[Mago\AvailableUntil(80399)]
    public const XML_DECLARATION = 17;

    #[Mago\AvailableSince(80400)]
    public const int XML_DECLARATION = 17;

    #[Mago\AvailableUntil(80399)]
    public const LOADDTD = 1;

    #[Mago\AvailableSince(80400)]
    public const int LOADDTD = 1;

    #[Mago\AvailableUntil(80399)]
    public const DEFAULTATTRS = 2;

    #[Mago\AvailableSince(80400)]
    public const int DEFAULTATTRS = 2;

    #[Mago\AvailableUntil(80399)]
    public const VALIDATE = 3;

    #[Mago\AvailableSince(80400)]
    public const int VALIDATE = 3;

    #[Mago\AvailableUntil(80399)]
    public const SUBST_ENTITIES = 4;

    #[Mago\AvailableSince(80400)]
    public const int SUBST_ENTITIES = 4;

    public int $attributeCount;

    public string $baseURI;

    public int $depth;

    public bool $hasAttributes;

    public bool $hasValue;

    public bool $isDefault;

    public bool $isEmptyElement;

    public string $localName;

    public string $name;

    public string $namespaceURI;

    public int $nodeType;

    public string $prefix;

    public string $value;

    public string $xmlLang;

    /** @return true */
    #[Mago\AvailableUntil(80399)]
    public function close() {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80400)]
    public function close(): true {}

    /** @tentative-return-type */
    public function getAttribute(string $name): ?string {}

    /** @tentative-return-type */
    public function getAttributeNo(int $index): ?string {}

    /** @tentative-return-type */
    public function getAttributeNs(string $name, string $namespace): ?string {}

    /** @tentative-return-type */
    public function getParserProperty(int $property): bool {}

    /** @tentative-return-type */
    public function isValid(): bool {}

    /** @tentative-return-type */
    public function lookupNamespace(string $prefix): ?string {}

    /** @tentative-return-type */
    public function moveToAttribute(string $name): bool {}

    /** @tentative-return-type */
    public function moveToAttributeNo(int $index): bool {}

    /** @tentative-return-type */
    public function moveToAttributeNs(string $name, string $namespace): bool {}

    /** @tentative-return-type */
    public function moveToElement(): bool {}

    /** @tentative-return-type */
    public function moveToFirstAttribute(): bool {}

    /** @tentative-return-type */
    public function moveToNextAttribute(): bool {}

    /** @tentative-return-type */
    public function read(): bool {}

    /** @tentative-return-type */
    public function next(?string $name = null): bool {}

    /** @return bool|XMLReader */
    public static function open(string $uri, ?string $encoding = null, int $flags = 0) {}

    #[Mago\AvailableSince(80400)]
    public static function fromUri(string $uri, ?string $encoding = null, int $flags = 0): static {}

    /** @param resource $stream */
    #[Mago\AvailableSince(80400)]
    public static function fromStream(
        $stream,
        ?string $encoding = null,
        int $flags = 0,
        ?string $documentUri = null,
    ): static {}

    /** @tentative-return-type */
    public function readInnerXml(): string {}

    /** @tentative-return-type */
    public function readOuterXml(): string {}

    /** @tentative-return-type */
    public function readString(): string {}

    /** @tentative-return-type */
    public function setSchema(?string $filename): bool {}

    /** @tentative-return-type */
    public function setParserProperty(int $property, bool $value): bool {}

    /** @tentative-return-type */
    public function setRelaxNGSchema(?string $filename): bool {}

    /** @tentative-return-type */
    public function setRelaxNGSchemaSource(?string $source): bool {}

    /** @return bool|XMLReader */
    public static function XML(string $source, ?string $encoding = null, int $flags = 0) {}

    #[Mago\AvailableSince(80400)]
    public static function fromString(string $source, ?string $encoding = null, int $flags = 0): static {}

    /** @tentative-return-type */
    public function expand(?DOMNode $baseNode = null): DOMNode|false {}
}
