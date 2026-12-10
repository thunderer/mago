<?php

class PharException extends Exception {}

class Phar extends RecursiveDirectoryIterator implements RecursiveIterator, SeekableIterator, Countable, ArrayAccess
{
    public const int BZ2 = 8192;
    public const int GZ = 4096;
    public const int NONE = 0;
    public const int PHAR = 1;
    public const int TAR = 2;
    public const int ZIP = 3;
    public const int COMPRESSED = 61440;
    public const int PHP = 0;
    public const int PHPS = 1;
    public const int MD5 = 1;
    public const int OPENSSL = 16;
    public const int SHA1 = 2;
    public const int SHA256 = 3;
    public const int SHA512 = 4;

    #[Mago\AvailableSince(80100)]
    public const int OPENSSL_SHA256 = 17;

    #[Mago\AvailableSince(80100)]
    public const int OPENSSL_SHA512 = 18;

    /**
     * @throws BadMethodCallException
     * @throws UnexpectedValueException
     */
    public function __construct(
        string $filename,
        int $flags = FilesystemIterator::SKIP_DOTS | FilesystemIterator::UNIX_PATHS,
        ?string $alias = null,
    ) {}

    public function __destruct() {}

    /** @tentative-return-type */
    public function addEmptyDir(string $directory): void {}

    /** @tentative-return-type */
    public function addFile(string $filename, ?string $localName = null): void {}

    /** @tentative-return-type */
    public function addFromString(string $localName, string $contents): void {}

    /** @tentative-return-type */
    public function buildFromDirectory(string $directory, string $pattern = ''): array {}

    /** @tentative-return-type */
    public function buildFromIterator(Traversable $iterator, ?string $baseDirectory = null): array {}

    /** @tentative-return-type */
    public function compressFiles(int $compression): void {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function decompressFiles() {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function decompressFiles(): true {}

    /** @tentative-return-type */
    public function compress(int $compression, ?string $extension = null): ?Phar {}

    /** @tentative-return-type */
    public function decompress(?string $extension = null): ?Phar {}

    /** @tentative-return-type */
    public function convertToExecutable(
        ?int $format = null,
        ?int $compression = null,
        ?string $extension = null,
    ): ?Phar {}

    /** @tentative-return-type */
    public function convertToData(
        ?int $format = null,
        ?int $compression = null,
        ?string $extension = null,
    ): ?PharData {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function copy(string $from, string $to) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function copy(string $from, string $to): true {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function count(int $mode = COUNT_NORMAL): int {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function delete(string $localName) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function delete(string $localName): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function delMetadata() {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function delMetadata(): true {}

    /** @tentative-return-type */
    public function extractTo(string $directory, array|string|null $files = null, bool $overwrite = false): bool {}

    /** @tentative-return-type */
    public function getAlias(): ?string {}

    /** @tentative-return-type */
    public function getMetadata(array $unserializeOptions = []): mixed {}

    /** @tentative-return-type */
    public function getModified(): bool {}

    /**
     * @return false|array{
     *   hash: string,
     *   hash_type: string
     * }
     * @tentative-return-type
     */
    public function getSignature(): array|false {}

    /** @tentative-return-type */
    public function getStub(): string {}

    /** @tentative-return-type */
    public function getVersion(): string {}

    /** @tentative-return-type */
    public function hasMetadata(): bool {}

    /** @tentative-return-type */
    public function isBuffering(): bool {}

    /** @tentative-return-type */
    public function isCompressed(): int|false {}

    /** @tentative-return-type */
    public function isFileFormat(int $format): bool {}

    /** @tentative-return-type */
    public function isWritable(): bool {}

    /**
     * @param string $localName
     * @tentative-return-type
     */
    public function offsetExists($localName): bool {}

    /**
     * @param string $localName
     * @tentative-return-type
     */
    public function offsetGet($localName): SplFileInfo {}

    /**
     * @param string $localName
     * @param string $value
     * @tentative-return-type
     */
    public function offsetSet($localName, $value): void {}

    /**
     * @param string $localName
     * @tentative-return-type
     */
    public function offsetUnset($localName): void {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80399)]
    public function setAlias(string $alias): bool {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setAlias(string $alias): true {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80399)]
    public function setDefaultStub(?string $index = null, ?string $webIndex = null): bool {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setDefaultStub(?string $index = null, ?string $webIndex = null): true {}

    /** @tentative-return-type */
    public function setMetadata(mixed $metadata): void {}

    /** @tentative-return-type */
    public function setSignatureAlgorithm(int $algo, ?string $privateKey = null): void {}

    /**
     * @param string $stub
     * @return bool
     */
    #[Mago\AvailableUntil(80399)]
    public function setStub($stub, int $length = UNKNOWN) {}

    /**
     * @param string $stub
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setStub($stub, int $length = UNKNOWN): true {}

    /** @tentative-return-type */
    public function startBuffering(): void {}

    /** @tentative-return-type */
    public function stopBuffering(): void {}

    final public static function apiVersion(): string {}

    final public static function canCompress(int $compression = 0): bool {}

    final public static function canWrite(): bool {}

    final public static function createDefaultStub(?string $index = null, ?string $webIndex = null): string {}

    /**
     * @return list<non-empty-string>
     */
    final public static function getSupportedCompression(): array {}

    /**
     * @return list<non-empty-string>
     */
    final public static function getSupportedSignatures(): array {}

    final public static function interceptFileFuncs(): void {}

    final public static function isValidPharFilename(string $filename, bool $executable = true): bool {}

    final public static function loadPhar(string $filename, ?string $alias = null): bool {}

    final public static function mapPhar(?string $alias = null, int $offset = 0): bool {}

    final public static function running(bool $returnPhar = true): string {}

    final public static function mount(string $pharPath, string $externalPath): void {}

    final public static function mungServer(array $variables): void {}

    /**
     * @throws PharException
     */
    #[Mago\AvailableUntil(80399)]
    final public static function unlinkArchive(string $filename): bool {}

    /**
     * @throws PharException
     */
    #[Mago\AvailableSince(80400)]
    final public static function unlinkArchive(string $filename): true {}

    final public static function webPhar(
        ?string $alias = null,
        ?string $index = null,
        ?string $fileNotFoundScript = null,
        array $mimeTypes = [],
        ?callable $rewrite = null,
    ): void {}
}

class PharData extends RecursiveDirectoryIterator implements RecursiveIterator, SeekableIterator, Countable, ArrayAccess
{
    /**
     * @throws BadMethodCallException
     * @throws UnexpectedValueException
     */
    public function __construct(
        string $filename,
        int $flags = FilesystemIterator::SKIP_DOTS | FilesystemIterator::UNIX_PATHS,
        ?string $alias = null,
        int $format = 0,
    ) {}

    public function __destruct() {}

    /** @tentative-return-type */
    public function addEmptyDir(string $directory): void {}

    /** @tentative-return-type */
    public function addFile(string $filename, ?string $localName = null): void {}

    /** @tentative-return-type */
    public function addFromString(string $localName, string $contents): void {}

    /** @tentative-return-type */
    public function buildFromDirectory(string $directory, string $pattern = ''): array {}

    /** @tentative-return-type */
    public function buildFromIterator(Traversable $iterator, ?string $baseDirectory = null): array {}

    /** @tentative-return-type */
    public function compressFiles(int $compression): void {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function decompressFiles() {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function decompressFiles(): true {}

    /** @tentative-return-type */
    public function compress(int $compression, ?string $extension = null): ?PharData {}

    /** @tentative-return-type */
    public function decompress(?string $extension = null): ?PharData {}

    /** @tentative-return-type */
    public function convertToExecutable(
        ?int $format = null,
        ?int $compression = null,
        ?string $extension = null,
    ): ?Phar {}

    /** @tentative-return-type */
    public function convertToData(
        ?int $format = null,
        ?int $compression = null,
        ?string $extension = null,
    ): ?PharData {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function copy(string $from, string $to) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function copy(string $from, string $to): true {}

    /**
     * @return int<0, max>
     * @tentative-return-type
     */
    public function count(int $mode = COUNT_NORMAL): int {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function delete(string $localName) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function delete(string $localName): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function delMetadata() {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function delMetadata(): true {}

    /** @tentative-return-type */
    public function extractTo(string $directory, array|string|null $files = null, bool $overwrite = false): bool {}

    /** @tentative-return-type */
    public function getAlias(): ?string {}

    /** @tentative-return-type */
    public function getMetadata(array $unserializeOptions = []): mixed {}

    /** @tentative-return-type */
    public function getModified(): bool {}

    /**
     * @return false|array{
     *   hash: string,
     *   hash_type: string
     * }
     * @tentative-return-type
     */
    public function getSignature(): array|false {}

    /** @tentative-return-type */
    public function getStub(): string {}

    /** @tentative-return-type */
    public function getVersion(): string {}

    /** @tentative-return-type */
    public function hasMetadata(): bool {}

    /** @tentative-return-type */
    public function isBuffering(): bool {}

    /** @tentative-return-type */
    public function isCompressed(): int|false {}

    /** @tentative-return-type */
    public function isFileFormat(int $format): bool {}

    /** @tentative-return-type */
    public function isWritable(): bool {}

    /**
     * @param string $localName
     * @tentative-return-type
     */
    public function offsetExists($localName): bool {}

    /**
     * @param string $localName
     * @tentative-return-type
     */
    public function offsetGet($localName): SplFileInfo {}

    /**
     * @param string $localName
     * @param string $value
     * @tentative-return-type
     */
    public function offsetSet($localName, $value): void {}

    /**
     * @param string $localName
     * @tentative-return-type
     */
    public function offsetUnset($localName): void {}

    /** @tentative-return-type */
    public function setAlias(string $alias): bool {}

    /** @tentative-return-type */
    public function setDefaultStub(?string $index = null, ?string $webIndex = null): bool {}

    /** @tentative-return-type */
    public function setMetadata(mixed $metadata): void {}

    /** @tentative-return-type */
    public function setSignatureAlgorithm(int $algo, ?string $privateKey = null): void {}

    /**
     * @param resource|string $stub
     * @return bool
     */
    #[Mago\AvailableUntil(80399)]
    public function setStub($stub, int $length = UNKNOWN) {}

    /**
     * @param resource|string $stub
     */
    #[Mago\AvailableSince(80400)]
    public function setStub($stub, int $length = UNKNOWN): true {}

    /** @tentative-return-type */
    public function startBuffering(): void {}

    /** @tentative-return-type */
    public function stopBuffering(): void {}

    final public static function apiVersion(): string {}

    final public static function canCompress(int $compression = 0): bool {}

    final public static function canWrite(): bool {}

    final public static function createDefaultStub(?string $index = null, ?string $webIndex = null): string {}

    /**
     * @return list<non-empty-string>
     */
    final public static function getSupportedCompression(): array {}

    /**
     * @return list<non-empty-string>
     */
    final public static function getSupportedSignatures(): array {}

    final public static function interceptFileFuncs(): void {}

    final public static function isValidPharFilename(string $filename, bool $executable = true): bool {}

    final public static function loadPhar(string $filename, ?string $alias = null): bool {}

    final public static function mapPhar(?string $alias = null, int $offset = 0): bool {}

    final public static function running(bool $returnPhar = true): string {}

    final public static function mount(string $pharPath, string $externalPath): void {}

    final public static function mungServer(array $variables): void {}

    /**
     * @throws PharException
     */
    #[Mago\AvailableUntil(80399)]
    final public static function unlinkArchive(string $filename): bool {}

    /**
     * @throws PharException
     */
    #[Mago\AvailableSince(80400)]
    final public static function unlinkArchive(string $filename): true {}

    final public static function webPhar(
        ?string $alias = null,
        ?string $index = null,
        ?string $fileNotFoundScript = null,
        array $mimeTypes = [],
        ?callable $rewrite = null,
    ): void {}
}

class PharFileInfo extends SplFileInfo
{
    public function __construct(string $filename) {}

    public function __destruct() {}

    /** @tentative-return-type */
    public function chmod(int $perms): void {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function compress(int $compression) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function compress(int $compression): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function decompress() {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function decompress(): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function delMetadata() {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function delMetadata(): true {}

    /** @tentative-return-type */
    public function getCompressedSize(): int {}

    /** @tentative-return-type */
    public function getCRC32(): int {}

    /** @tentative-return-type */
    public function getContent(): string {}

    /** @tentative-return-type */
    public function getMetadata(array $unserializeOptions = []): mixed {}

    /** @tentative-return-type */
    public function getPharFlags(): int {}

    /** @tentative-return-type */
    public function hasMetadata(): bool {}

    /** @tentative-return-type */
    public function isCompressed(?int $compression = null): bool {}

    /** @tentative-return-type */
    public function isCRCChecked(): bool {}

    /** @tentative-return-type */
    public function setMetadata(mixed $metadata): void {}
}
