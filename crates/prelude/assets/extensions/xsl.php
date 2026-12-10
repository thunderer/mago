<?php

/**
 * @var int
 */
const XSL_CLONE_AUTO = 0;

/**
 * @var int
 */
const XSL_CLONE_NEVER = -1;

/**
 * @var int
 */
const XSL_CLONE_ALWAYS = 1;

/**
 * @var int
 */
const XSL_SECPREF_NONE = UNKNOWN;

/**
 * @var int
 */
const XSL_SECPREF_READ_FILE = UNKNOWN;

/**
 * @var int
 */
const XSL_SECPREF_WRITE_FILE = UNKNOWN;

/**
 * @var int
 */
const XSL_SECPREF_CREATE_DIRECTORY = UNKNOWN;

/**
 * @var int
 */
const XSL_SECPREF_READ_NETWORK = UNKNOWN;

/**
 * @var int
 */
const XSL_SECPREF_WRITE_NETWORK = UNKNOWN;

/**
 * @var int
 */
const XSL_SECPREF_DEFAULT = UNKNOWN;

/**
 * @var int
 */
const LIBXSLT_VERSION = UNKNOWN;

/**
 * @var string
 */
const LIBXSLT_DOTTED_VERSION = UNKNOWN;

/**
 * @var int
 */
const LIBEXSLT_VERSION = UNKNOWN;

/**
 * @var string
 */
const LIBEXSLT_DOTTED_VERSION = UNKNOWN;

#[Mago\NotCloneable]
class XSLTProcessor
{
    public bool $doXInclude = false;

    public bool $cloneDocument = false;

    #[Mago\AvailableSince(80400)]
    public int $maxTemplateDepth;

    #[Mago\AvailableSince(80400)]
    public int $maxTemplateVars;

    /**
     * @param DOMDocument|DOM\Document|SimpleXMLElement $stylesheet
     * @tentative-return-type
     */
    public function importStylesheet(object $stylesheet): bool {}

    /**
     * @param DOMDocument|DOM\Document|SimpleXMLElement $document
     * @tentative-return-type
     */
    public function transformToDoc(object $document, ?string $returnClass = null): object|false {}

    /**
     * @param DOMDocument|DOM\Document|SimpleXMLElement $document
     * @tentative-return-type
     */
    public function transformToUri(object $document, string $uri): int {}

    /**
     * @param DOMDocument|DOM\Document|SimpleXMLElement $document
     * @tentative-return-type
     */
    public function transformToXml(object $document): string|null|false {}

    /** @tentative-return-type */
    public function setParameter(string $namespace, array|string $name, ?string $value = null): bool {}

    /** @tentative-return-type */
    public function getParameter(string $namespace, string $name): string|false {}

    /** @tentative-return-type */
    public function removeParameter(string $namespace, string $name): bool {}

    /** @tentative-return-type */
    public function hasExsltSupport(): bool {}

    /** @tentative-return-type */
    public function registerPHPFunctions(array|string|null $functions = null): void {}

    #[Mago\AvailableSince(80400)]
    public function registerPHPFunctionNS(string $namespaceURI, string $name, callable $callable): void {}

    /** @return true */
    #[Mago\AvailableUntil(80399)]
    public function setProfiling(?string $filename) {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80400)]
    public function setProfiling(?string $filename): true {}

    /** @tentative-return-type */
    public function setSecurityPrefs(int $preferences): int {}

    /** @tentative-return-type */
    public function getSecurityPrefs(): int {}
}
