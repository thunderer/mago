<?php

class ReflectionException extends Exception {}

interface Reflector extends Stringable
{
}

class Reflection
{
    /**
     * @return list<string>
     * @tentative-return-type
     */
    public static function getModifierNames(int $modifiers): array {}
}

/**
 * @template T of Fiber
 */
#[Mago\NotCloneable]
#[Mago\AvailableSince(80100)]
final class ReflectionFiber
{
    /**
     * @param T $fiber
     */
    public function __construct(Fiber $fiber) {}

    /**
     * @return T
     *
     * @pure
     */
    public function getFiber(): Fiber {}

    /**
     * @pure
     */
    public function getExecutingFile(): ?string {}

    /**
     * @pure
     */
    public function getExecutingLine(): ?int {}

    /**
     * @pure
     */
    public function getCallable(): callable {}

    /**
     * @return list<array<string, mixed>>
     *
     * @pure
     */
    public function getTrace(int $options = DEBUG_BACKTRACE_PROVIDE_OBJECT): array {}
}

#[Mago\NotCloneable]
final class ReflectionGenerator
{
    public function __construct(Generator $generator) {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getExecutingLine(): int {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80500)]
    public function getExecutingLine(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getExecutingFile(): string {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80500)]
    public function getExecutingFile(): string {}

    /**
     * @return list<array<string, mixed>>
     *
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getTrace(int $options = DEBUG_BACKTRACE_PROVIDE_OBJECT): array {}

    /**
     * @return list<array<string, mixed>>
     *
     * @pure
     */
    #[Mago\AvailableSince(80500)]
    public function getTrace(int $options = DEBUG_BACKTRACE_PROVIDE_OBJECT): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getFunction(): ReflectionFunctionAbstract {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80500)]
    public function getFunction(): ReflectionFunctionAbstract {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getThis(): ?object {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80500)]
    public function getThis(): ?object {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getExecutingGenerator(): Generator {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80500)]
    public function getExecutingGenerator(): Generator {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80400)]
    public function isClosed(): bool {}
}

#[Mago\NotCloneable]
class ReflectionExtension implements Reflector
{
    /**
     * @readonly
     */
    public string $name;

    /**
     * @throws ReflectionException
     */
    public function __construct(string $name) {}

    public function __toString(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getVersion(): ?string {}

    /**
     * @return array<string, ReflectionFunction>
     *
     * @pure
     * @tentative-return-type
     */
    public function getFunctions(): array {}

    /**
     * @return array<string, mixed>
     *
     * @pure
     * @tentative-return-type
     */
    public function getConstants(): array {}

    /**
     * @return array<string, mixed>
     *
     * @pure
     * @tentative-return-type
     */
    public function getINIEntries(): array {}

    /**
     * @return array<class-string, ReflectionClass>
     *
     * @pure
     * @tentative-return-type
     */
    public function getClasses(): array {}

    /**
     * @return list<class-string>
     *
     * @pure
     * @tentative-return-type
     */
    public function getClassNames(): array {}

    /**
     * @return array<string, string>
     *
     * @pure
     * @tentative-return-type
     */
    public function getDependencies(): array {}

    /** @tentative-return-type */
    public function info(): void {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPersistent(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isTemporary(): bool {}

    private function __clone(): void {}
}

abstract class ReflectionType implements Stringable
{
    /**
     * @pure
     * @tentative-return-type
     */
    public function allowsNull(): bool {}

    public function __toString(): string {}

    private function __clone(): void {}
}

#[Mago\NotCloneable]
class ReflectionNamedType extends ReflectionType
{
    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isBuiltin(): bool {}
}

#[Mago\NotCloneable]
#[Mago\AvailableSince(80100)]
class ReflectionIntersectionType extends ReflectionType
{
    /**
     * @return list<ReflectionType>
     *
     * @pure
     */
    public function getTypes(): array {}
}

#[Mago\NotCloneable]
class ReflectionUnionType extends ReflectionType
{
    /**
     * @return list<ReflectionNamedType|ReflectionIntersectionType>
     *
     * @pure
     */
    public function getTypes(): array {}
}

#[Mago\NotCloneable]
class ReflectionZendExtension implements Reflector
{
    /**
     * @readonly
     */
    public string $name;

    /**
     * @throws ReflectionException
     */
    public function __construct(string $name) {}

    public function __toString(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getVersion(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getAuthor(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getURL(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getCopyright(): string {}

    private function __clone(): void {}
}

/**
 * @template T of object
 */
#[Mago\AvailableUntil(80099)]
#[Mago\NotCloneable]
class ReflectionAttribute
{
    /**
     * @var class-string<T>
     *
     * @readonly
     */
    #[Mago\AvailableSince(80400)]
    public string $name;

    #[Mago\AvailableUntil(80399)]
    public const IS_INSTANCEOF = 2;

    #[Mago\AvailableSince(80400)]
    public const int IS_INSTANCEOF = 2;

    private function __construct() {}

    /**
     * @return class-string<T>
     *
     * @pure
     */
    public function getName(): string {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function inNamespace(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function getNamespaceName(): string {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function getShortName(): string {}

    /**
     * @pure
     */
    public function getTarget(): int {}

    /**
     * @pure
     */
    public function isRepeated(): bool {}

    /**
     * @pure
     */
    public function getArguments(): array {}

    /**
     * @return T
     */
    public function newInstance(): object {}

    private function __clone(): void {}

}

/**
 * @template T of object
 */
#[Mago\AvailableSince(80100)]
#[Mago\NotCloneable]
class ReflectionAttribute implements Reflector
{
    /**
     * @var class-string<T>
     *
     * @readonly
     */
    #[Mago\AvailableSince(80400)]
    public string $name;

    #[Mago\AvailableUntil(80399)]
    public const IS_INSTANCEOF = 2;

    #[Mago\AvailableSince(80400)]
    public const int IS_INSTANCEOF = 2;

    private function __construct() {}

    #[Mago\AvailableSince(80100)]
    public function __toString(): string {}

    /**
     * @return class-string<T>
     *
     * @pure
     */
    public function getName(): string {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function inNamespace(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function getNamespaceName(): string {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function getShortName(): string {}

    /**
     * @pure
     */
    public function getTarget(): int {}

    /**
     * @pure
     */
    public function isRepeated(): bool {}

    /**
     * @pure
     */
    public function getArguments(): array {}

    /**
     * @return T
     */
    public function newInstance(): object {}

    private function __clone(): void {}

}

/**
 * @template T of object = object
 */
#[Mago\NotCloneable]
class ReflectionClassConstant implements Reflector
{
    /**
     * @readonly
     */
    public string $name;

    /**
     * @var class-string<T>
     *
     * @readonly
     */
    public string $class;

    #[Mago\AvailableUntil(80399)]
    public const IS_PUBLIC = 1;

    #[Mago\AvailableSince(80400)]
    public const int IS_PUBLIC = 1;

    #[Mago\AvailableUntil(80399)]
    public const IS_PROTECTED = 2;

    #[Mago\AvailableSince(80400)]
    public const int IS_PROTECTED = 2;

    #[Mago\AvailableUntil(80399)]
    public const IS_PRIVATE = 4;

    #[Mago\AvailableSince(80400)]
    public const int IS_PRIVATE = 4;

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80399)]
    public const IS_FINAL = 32;

    #[Mago\AvailableSince(80400)]
    public const int IS_FINAL = 32;

    /**
     * @param class-string<T>|T $class
     *
     * @throws ReflectionException
     */
    public function __construct(string|object $class, string $constant) {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDeclaringClass(): ReflectionClass {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDocComment(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getModifiers(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getValue(): mixed {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPrivate(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isProtected(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPublic(): bool {}

    public function __toString(): string {}

    /**
     * @template A of object
     *
     * @param class-string<A>|null $name
     * @param int $flags
     *
     * @return list<ReflectionAttribute<A>>
     *
     * @pure
     */
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    private function __clone(): void {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function isEnumCase(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function isFinal(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80300)]
    public function hasType(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80300)]
    public function getType(): ?ReflectionType {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80400)]
    public function isDeprecated(): bool {}
}

#[Mago\AvailableSince(80400)]
enum PropertyHookType: string
{
    case Get = 'get';
    case Set = 'set';
}

/**
 * @template T of object = object
 */
#[Mago\NotCloneable]
class ReflectionProperty implements Reflector
{
    #[Mago\AvailableSince(80500)]
    public function getMangledName(): string {}

    #[Mago\AvailableSince(80400)]
    public const int IS_ABSTRACT = 64;

    #[Mago\AvailableSince(80400)]
    public const int IS_VIRTUAL = 512;

    #[Mago\AvailableUntil(80399)]
    public const IS_STATIC = 16;

    #[Mago\AvailableSince(80400)]
    public const int IS_STATIC = 16;

    #[Mago\AvailableUntil(80399)]
    public const IS_PUBLIC = 1;

    #[Mago\AvailableSince(80400)]
    public const int IS_PUBLIC = 1;

    #[Mago\AvailableUntil(80399)]
    public const IS_PROTECTED = 2;

    #[Mago\AvailableSince(80400)]
    public const int IS_PROTECTED = 2;

    #[Mago\AvailableUntil(80399)]
    public const IS_PRIVATE = 4;

    #[Mago\AvailableSince(80400)]
    public const int IS_PRIVATE = 4;

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80399)]
    public const IS_READONLY = 128;

    #[Mago\AvailableSince(80400)]
    public const int IS_READONLY = 128;

    #[Mago\AvailableSince(80400)]
    public const int IS_PROTECTED_SET = 2048;

    #[Mago\AvailableSince(80400)]
    public const int IS_PRIVATE_SET = 4096;

    #[Mago\AvailableSince(80400)]
    public const int IS_FINAL = 32;

    /**
     * @readonly
     */
    public string $name;

    /**
     * @var class-string<T>
     *
     * @readonly
     */
    public string $class;

    /**
     * @param class-string<T>|T $class
     *
     * @throws ReflectionException
     */
    public function __construct(object|string $class, string $property) {}

    public function __toString(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getValue(?object $object = null): mixed {}

    /** @tentative-return-type */
    public function setValue(mixed $objectOrValue, mixed $value = UNKNOWN): void {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPublic(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPrivate(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isProtected(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isStatic(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isDefault(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getModifiers(): int {}

    /**
     * @return ReflectionClass<T>
     *
     * @pure
     * @tentative-return-type
     */
    public function getDeclaringClass(): ReflectionClass {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDocComment(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'as it has no effect')]
    public function setAccessible(bool $accessible): void {}

    /**
     * @return ReflectionNamedType|ReflectionUnionType|ReflectionIntersectionType|null
     *
     * @pure
     * @tentative-return-type
     */
    public function getType(): ?ReflectionType {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasType(): bool {}

    /**
     * @param ?T $object
     *
     * @pure
     * @tentative-return-type
     */
    public function isInitialized(?object $object = null): bool {}

    /**
     * @pure
     */
    public function isPromoted(): bool {}

    private function __clone(): void {}

    public function hasDefaultValue(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDefaultValue(): mixed {}

    /**
     * @template A of object
     *
     * @param class-string<A>|null $name
     * @param int $flags
     *
     * @return list<ReflectionAttribute<A>>
     *
     * @pure
     */
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    #[Mago\AvailableSince(80100)]
    public function isReadOnly(): bool {}

    #[Mago\AvailableSince(80400)]
    public function getRawValue(object $object): mixed {}

    #[Mago\AvailableSince(80400)]
    public function setRawValue(object $object, mixed $value): void {}

    #[Mago\AvailableSince(80400)]
    public function isAbstract(): bool {}

    #[Mago\AvailableSince(80400)]
    public function isVirtual(): bool {}

    #[Mago\AvailableSince(80400)]
    public function getSettableType(): ?ReflectionType {}

    #[Mago\AvailableSince(80400)]
    public function hasHooks(): bool {}

    #[Mago\AvailableSince(80400)]
    public function getHooks(): array {}

    #[Mago\AvailableSince(80400)]
    public function hasHook(PropertyHookType $type): bool {}

    #[Mago\AvailableSince(80400)]
    public function getHook(PropertyHookType $type): ?ReflectionMethod {}

    #[Mago\AvailableSince(80400)]
    public function isPrivateSet(): bool {}

    #[Mago\AvailableSince(80400)]
    public function isProtectedSet(): bool {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function setRawValueWithoutLazyInitialization(object $object, mixed $value): void {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function skipLazyInitialization(object $object): void {}

    #[Mago\AvailableSince(80400)]
    public function isDynamic(): bool {}

    #[Mago\AvailableSince(80400)]
    public function isFinal(): bool {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function isLazy(object $object): bool {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80600)]
    public function isReadable(?string $scope, ?object $object = null): bool {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80600)]
    public function isWritable(?string $scope, ?object $object = null): bool {}
}

#[Mago\NotCloneable]
final class ReflectionReference
{
    private function __construct() {}

    public static function fromArrayElement(array $array, string|int $key): ?ReflectionReference {}

    /**
     * @pure
     */
    public function getId(): string {}

    private function __clone(): void {}
}

#[Mago\NotCloneable]
#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
final class ReflectionConstant implements Reflector
{
    #[Mago\AvailableSince(80500)]
    public function getFileName(): string|false {}

    #[Mago\AvailableSince(80500)]
    public function getExtension(): ?ReflectionExtension {}

    #[Mago\AvailableSince(80500)]
    public function getExtensionName(): string|false {}

    /**
     * @return list<ReflectionAttribute<object>>
     */
    #[Mago\AvailableSince(80500)]
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    /**
     * @readonly
     */
    public string $name;

    public function __construct(string $name) {}

    public function getName(): string {}

    #[Mago\AvailableSince(80600)]
    public function inNamespace(): bool {}

    public function getNamespaceName(): string {}

    public function getShortName(): string {}

    public function getValue(): mixed {}

    public function isDeprecated(): bool {}

    public function __toString(): string {}
}

#[Mago\NotCloneable]
#[Mago\AvailableSince(80500)]
class ReflectionConstant implements Reflector
{
    #[Mago\AvailableSince(80500)]
    public function getFileName(): string|false {}

    #[Mago\AvailableSince(80500)]
    public function getExtension(): ?ReflectionExtension {}

    #[Mago\AvailableSince(80500)]
    public function getExtensionName(): string|false {}

    /**
     * @return list<ReflectionAttribute<object>>
     */
    #[Mago\AvailableSince(80500)]
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    /**
     * @readonly
     */
    public string $name;

    public function __construct(string $name) {}

    public function getName(): string {}

    #[Mago\AvailableSince(80600)]
    public function inNamespace(): bool {}

    public function getNamespaceName(): string {}

    public function getShortName(): string {}

    public function getValue(): mixed {}

    public function isDeprecated(): bool {}

    public function __toString(): string {}
}

#[Mago\NotCloneable]
class ReflectionParameter implements Reflector
{
    /**
     * @readonly
     */
    public string $name;

    /**
     * @param string|array{0: class-string, 1: string}|object $function
     *
     * @throws ReflectionException
     */
    public function __construct(string|array|object $function, string|int $param) {}

    public function __toString(): string {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80600)]
    public function getDocComment(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPassedByReference(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function canBePassedByValue(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDeclaringFunction(): ReflectionFunctionAbstract {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDeclaringClass(): ?ReflectionClass {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Deprecated(
        since: '8.0',
        reason: 'Use ReflectionParameter::getType() and the ReflectionType APIs should be used instead.',
    )]
    public function getClass(): ?ReflectionClass {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasType(): bool {}

    /**
     * @return ReflectionNamedType|ReflectionUnionType|ReflectionIntersectionType|null
     *
     * @pure
     * @tentative-return-type
     */
    public function getType(): ?ReflectionType {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Deprecated(
        since: '8.0',
        reason: 'Use ReflectionParameter::getType() and the ReflectionType APIs should be used instead.',
    )]
    public function isArray(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Deprecated(
        since: '8.0',
        reason: 'Use ReflectionParameter::getType() and the ReflectionType APIs should be used instead.',
    )]
    public function isCallable(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function allowsNull(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getPosition(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isOptional(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isDefaultValueAvailable(): bool {}

    /**
     * @throws ReflectionException
     *
     * @pure
     * @tentative-return-type
     */
    public function getDefaultValue(): mixed {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isDefaultValueConstant(): bool {}

    /**
     * @throws ReflectionException
     *
     * @pure
     * @tentative-return-type
     */
    public function getDefaultValueConstantName(): ?string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isVariadic(): bool {}

    /**
     * @pure
     */
    public function isPromoted(): bool {}

    /**
     * @template A of object
     *
     * @param class-string<A>|null $name
     * @param int $flags
     *
     * @return list<ReflectionAttribute<A>>
     *
     * @pure
     */
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    private function __clone(): void {}
}

abstract class ReflectionFunctionAbstract implements Reflector
{
    /**
     * @readonly
     */
    public string $name;

    private function __clone(): void {}

    /** @tentative-return-type */
    public function inNamespace(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isClosure(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isDeprecated(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isInternal(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isUserDefined(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isGenerator(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isVariadic(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getClosureThis(): ?object {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getClosureScopeClass(): ?ReflectionClass {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getClosureCalledClass(): ?ReflectionClass {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDocComment(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getEndLine(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getExtension(): ?ReflectionExtension {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getExtensionName(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getFileName(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getNamespaceName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getNumberOfParameters(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getNumberOfRequiredParameters(): int {}

    /**
     * @return ReflectionParameter[]
     *
     * @pure
     * @tentative-return-type
     */
    public function getParameters(): array {}

    /**
     * @return ReflectionNamedType|ReflectionUnionType|ReflectionIntersectionType|null
     *
     * @pure
     * @tentative-return-type
     */
    public function getReturnType(): ?ReflectionType {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getShortName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getStartLine(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getStaticVariables(): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function returnsReference(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasReturnType(): bool {}

    /**
     * @template A of object
     *
     * @param class-string<A>|null $name
     *
     * @return list<ReflectionAttribute<A>>
     *
     * @pure
     */
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function getClosureUsedVariables(): array {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function hasTentativeReturnType(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function getTentativeReturnType(): ?ReflectionType {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80100)]
    public function isStatic(): bool {}
}

#[Mago\NotCloneable]
class ReflectionFunction extends ReflectionFunctionAbstract
{
    #[Mago\AvailableUntil(80399)]
    public const IS_DEPRECATED = 2048;

    #[Mago\AvailableSince(80400)]
    public const int IS_DEPRECATED = 2048;

    /**
     * @throws ReflectionException
     */
    public function __construct(Closure|string $function) {}

    public function __toString(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[\Deprecated(since: '8.0', reason: 'ReflectionFunction can no longer be constructed for disabled functions.')]
    public function isDisabled(): bool {}

    /** @tentative-return-type */
    public function invoke(mixed ...$args): mixed {}

    /** @tentative-return-type */
    public function invokeArgs(array $args): mixed {}

    /**
     * @return Closure|null
     *
     * @pure
     * @tentative-return-type
     */
    public function getClosure(): Closure {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80200)]
    public function isAnonymous(): bool {}
}

/**
 * @template T of object = object
 */
#[Mago\NotCloneable]
class ReflectionMethod extends ReflectionFunctionAbstract
{
    /**
     * @var class-string<T>
     *
     * @readonly
     */
    public string $class;

    #[Mago\AvailableUntil(80399)]
    public const IS_STATIC = 16;

    #[Mago\AvailableSince(80400)]
    public const int IS_STATIC = 16;

    #[Mago\AvailableUntil(80399)]
    public const IS_PUBLIC = 1;

    #[Mago\AvailableSince(80400)]
    public const int IS_PUBLIC = 1;

    #[Mago\AvailableUntil(80399)]
    public const IS_PROTECTED = 2;

    #[Mago\AvailableSince(80400)]
    public const int IS_PROTECTED = 2;

    #[Mago\AvailableUntil(80399)]
    public const IS_PRIVATE = 4;

    #[Mago\AvailableSince(80400)]
    public const int IS_PRIVATE = 4;

    #[Mago\AvailableUntil(80399)]
    public const IS_ABSTRACT = 64;

    #[Mago\AvailableSince(80400)]
    public const int IS_ABSTRACT = 64;

    #[Mago\AvailableUntil(80399)]
    public const IS_FINAL = 32;

    #[Mago\AvailableSince(80400)]
    public const int IS_FINAL = 32;

    /**
     * @param class-string<T>|T $objectOrMethod
     *
     * @throws ReflectionException
     */
    public function __construct(object|string $objectOrMethod, ?string $method = null) {}

    public function __toString(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPublic(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isPrivate(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isProtected(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isAbstract(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isFinal(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isStatic(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isConstructor(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isDestructor(): bool {}

    /**
     * @param T|null $object
     *
     * @throws ValueError
     * @throws ReflectionException
     * @tentative-return-type
     */
    public function getClosure(?object $object = null): Closure {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getModifiers(): int {}

    /**
     * @param T|null $object
     *
     * @throws ReflectionException
     * @tentative-return-type
     */
    public function invoke(null|object $object, mixed ...$args): mixed {}

    /**
     * @param T|null $object
     *
     * @throws ReflectionException
     * @tentative-return-type
     */
    public function invokeArgs(?object $object, array $args): mixed {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDeclaringClass(): ReflectionClass {}

    /**
     * @throws ReflectionException
     *
     * @pure
     * @tentative-return-type
     */
    public function getPrototype(): ReflectionMethod {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Deprecated(since: '8.5', message: 'as it has no effect')]
    public function setAccessible(bool $accessible): void {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80200)]
    public function hasPrototype(): bool {}

    #[Mago\AvailableSince(80300)]
    public static function createFromMethodName(string $method): static {}
}

/**
 * @template T of object = object
 */
#[Mago\NotCloneable]
class ReflectionClass implements Reflector
{
    /**
     * @var class-string<T>
     */
    public string $name;

    #[Mago\AvailableUntil(80399)]
    public const IS_IMPLICIT_ABSTRACT = 16;

    #[Mago\AvailableSince(80400)]
    public const int IS_IMPLICIT_ABSTRACT = 16;

    #[Mago\AvailableUntil(80399)]
    public const IS_EXPLICIT_ABSTRACT = 64;

    #[Mago\AvailableSince(80400)]
    public const int IS_EXPLICIT_ABSTRACT = 64;

    #[Mago\AvailableUntil(80399)]
    public const IS_FINAL = 32;

    #[Mago\AvailableSince(80400)]
    public const int IS_FINAL = 32;

    #[Mago\AvailableSince(80200)]
    #[Mago\AvailableUntil(80399)]
    public const IS_READONLY = 65536;

    #[Mago\AvailableSince(80400)]
    public const int IS_READONLY = 65536;

    #[Mago\AvailableSince(80400)]
    public const int SKIP_INITIALIZATION_ON_SERIALIZE = 8;

    #[Mago\AvailableSince(80400)]
    public const int SKIP_DESTRUCTOR = 16;

    /**
     * @param class-string<T>|T $objectOrClass
     *
     * @throws ReflectionException
     */
    public function __construct(object|string $objectOrClass) {}

    public function __toString(): string {}

    /**
     * @pure
     *
     * @return class-string<T>
     * @tentative-return-type
     */
    public function getName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isInternal(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isUserDefined(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isInstantiable(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isCloneable(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getFileName(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getStartLine(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getEndLine(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDocComment(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getConstructor(): ?ReflectionMethod {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasMethod(string $name): bool {}

    /**
     * @throws ReflectionException
     *
     * @return ReflectionMethod<T>
     *
     * @pure
     * @tentative-return-type
     */
    public function getMethod(string $name): ReflectionMethod {}

    /**
     * @return list<ReflectionMethod<T>>
     *
     * @pure
     * @tentative-return-type
     */
    public function getMethods(?int $filter = null): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasProperty(string $name): bool {}

    /**
     * @return ReflectionProperty<T>
     *
     * @throws ReflectionException
     *
     * @pure
     * @tentative-return-type
     */
    public function getProperty(string $name): ReflectionProperty {}

    /**
     * @return list<ReflectionProperty<T>>
     *
     * @pure
     * @tentative-return-type
     */
    public function getProperties(?int $filter = null): array {}

    /**
     * @return false|ReflectionClassConstant<T>
     *
     * @pure
     * @tentative-return-type
     */
    public function getReflectionConstant(string $name): ReflectionClassConstant|false {}

    /**
     * @return list<ReflectionClassConstant<T>>
     *
     * @pure
     * @tentative-return-type
     */
    public function getReflectionConstants(?int $filter = null): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasConstant(string $name): bool {}

    /**
     * @return array<string, mixed>
     *
     * @pure
     * @tentative-return-type
     */
    public function getConstants(?int $filter = null): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getConstant(string $name): mixed {}

    /**
     * @return array<interface-string, ReflectionClass>
     *
     * @pure
     * @tentative-return-type
     */
    public function getInterfaces(): array {}

    /**
     * @return list<interface-string>
     * @tentative-return-type
     */
    public function getInterfaceNames(): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isAnonymous(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isInterface(): bool {}

    /**
     * @return array<trait-string, ReflectionClass>
     *
     * @pure
     * @tentative-return-type
     */
    public function getTraits(): array {}

    /**
     * @return list<trait-string>
     *
     * @pure
     * @tentative-return-type
     */
    public function getTraitNames(): array {}

    /**
     * @return array<string, string>
     *
     * @pure
     * @tentative-return-type
     */
    public function getTraitAliases(): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isTrait(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isAbstract(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isFinal(): bool {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80200)]
    public function isReadOnly(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getModifiers(): int {}

    /**
     * @pure
     *
     * @assert-if-true =T $object
     * @tentative-return-type
     */
    public function isInstance(object $object): bool {}

    /**
     * @return T
     *
     * @throws ReflectionException
     * @tentative-return-type
     */
    public function newInstance(mixed ...$args): object {}

    /**
     * @return T
     *
     * @throws ReflectionException
     * @tentative-return-type
     */
    public function newInstanceWithoutConstructor(): object {}

    /**
     * @return T|null
     *
     * @throws ReflectionException
     * @tentative-return-type
     */
    public function newInstanceArgs(array $args = []): ?object {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getParentClass(): ReflectionClass|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isSubclassOf(ReflectionClass|string $class): bool {}

    /**
     * @pure
     * @tentative-return-type
     * @return array
     */
    #[Mago\AvailableUntil(80299)]
    public function getStaticProperties(): array|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function getStaticProperties(): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getStaticPropertyValue(string $name, mixed $default = UNKNOWN): mixed {}

    /** @tentative-return-type */
    public function setStaticPropertyValue(string $name, mixed $value): void {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDefaultProperties(): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isIterateable(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isIterable(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function implementsInterface(ReflectionClass|string $interface): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getExtension(): ?ReflectionExtension {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getExtensionName(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function inNamespace(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getNamespaceName(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getShortName(): string {}

    /**
     * @template A of object
     *
     * @param class-string<A>|null $name
     *
     * @return list<ReflectionAttribute<A>>
     *
     * @pure
     */
    public function getAttributes(?string $name = null, int $flags = 0): array {}

    private function __clone(): void {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function isEnum(): bool {}

    /**
     * @return T
     */
    #[Mago\AvailableSince(80400)]
    public function newLazyGhost(callable $initializer, int $options = 0): object {}

    /**
     * @return T
     */
    #[Mago\AvailableSince(80400)]
    public function newLazyProxy(callable $factory, int $options = 0): object {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function resetAsLazyGhost(object $object, callable $initializer, int $options = 0): void {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function resetAsLazyProxy(object $object, callable $factory, int $options = 0): void {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function initializeLazyObject(object $object): object {}

    /**
     * @param T $object
     *
     * @pure
     */
    #[Mago\AvailableSince(80400)]
    public function isUninitializedLazyObject(object $object): bool {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function markLazyObjectAsInitialized(object $object): object {}

    /**
     * @param T $object
     */
    #[Mago\AvailableSince(80400)]
    public function getLazyInitializer(object $object): ?callable {}
}

/**
 * @template T of object = object
 *
 * @extends ReflectionClass<T>
 */
class ReflectionObject extends ReflectionClass
{
    /**
     * @param T $object
     */
    public function __construct(object $object) {}
}

/**
 * @extends ReflectionClass<UnitEnum|BackedEnum>
 */
#[Mago\AvailableSince(80100)]
class ReflectionEnum extends ReflectionClass
{
    public function __construct(object|string $objectOrClass) {}

    public function hasCase(string $name): bool {}

    /**
     * @return list<ReflectionEnumUnitCase|ReflectionEnumBackedCase>
     */
    public function getCases(): array {}

    /**
     * @throws ReflectionException
     */
    public function getCase(string $name): ReflectionEnumUnitCase {}

    /**
     * @pure
     */
    public function isBacked(): bool {}

    /**
     * @return ReflectionNamedType|null
     *
     * @pure
     */
    #[Mago\AvailableUntil(80199)]
    public function getBackingType(): ?ReflectionType {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80200)]
    public function getBackingType(): ?ReflectionNamedType {}
}

/**
 * @extends ReflectionClassConstant<UnitEnum>
 */
#[Mago\AvailableSince(80100)]
class ReflectionEnumUnitCase extends ReflectionClassConstant
{
    /**
     * @pure
     */
    public function getValue(): UnitEnum {}

    /**
     * @pure
     */
    public function getEnum(): ReflectionEnum {}
}

/**
 * @extends ReflectionEnumUnitCase<BackedEnum>
 */
#[Mago\AvailableSince(80100)]
class ReflectionEnumBackedCase extends ReflectionEnumUnitCase
{
    /**
     * @pure
     */
    public function getBackingValue(): int|string {}
}
