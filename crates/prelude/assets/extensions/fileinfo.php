<?php

#[Mago\NotCloneable]
class finfo
{
    public function __construct(int $flags = 0, ?string $magic_database = null) {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function set_flags(int $flags) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function set_flags(int $flags): true {}

    /**
     * @param null|resource $context
     *
     * @pure
     * @tentative-return-type
     */
    public function file(string $filename, int $flags = FILEINFO_NONE, mixed $context = null): string|false {}

    /**
     * @param null|resource $context
     *
     * @pure
     * @tentative-return-type
     */
    public function buffer(string $string, int $flags = FILEINFO_NONE, mixed $context = null): string|false {}
}

/**
 * @return false|finfo
 */
#[Mago\AvailableUntil(80099)]
function finfo_open(int $flags = 0, ?string $magic_database = null) {}

#[Mago\AvailableSince(80100)]
function finfo_open(int $flags = 0, ?string $magic_database = null): finfo|false {}

#[Mago\AvailableUntil(80099)]
#[Deprecated(since: '8.5', message: 'as finfo objects are freed automatically')]
function finfo_close($finfo): bool {}

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80499)]
#[Deprecated(since: '8.5', message: 'as finfo objects are freed automatically')]
function finfo_close(finfo $finfo): bool {}

#[Mago\AvailableSince(80500)]
#[Deprecated(since: '8.5', message: 'as finfo objects are freed automatically')]
function finfo_close(finfo $finfo): true {}

#[Mago\AvailableUntil(80099)]
function finfo_set_flags($finfo, int $flags): bool {}

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
function finfo_set_flags(finfo $finfo, int $flags): bool {}

#[Mago\AvailableSince(80400)]
function finfo_set_flags(finfo $finfo, int $flags): true {}

#[Mago\AvailableUntil(80099)]
function finfo_file($finfo, string $filename, int $flags = 0, $context = null): string|false {}

/**
 * @param finfo $finfo
 * @param null|resource $context
 */
#[Mago\AvailableSince(80100)]
function finfo_file(finfo $finfo, string $filename, int $flags = 0, $context = null): string|false {}

#[Mago\AvailableUntil(80099)]
function finfo_buffer($finfo, string $string, int $flags = FILEINFO_NONE, $context = null): string|false {}

/**
 * @param finfo $finfo
 * @param null|resource $context
 */
#[Mago\AvailableSince(80100)]
function finfo_buffer(finfo $finfo, string $string, int $flags = FILEINFO_NONE, $context = null): string|false {}

/**
 * @param resource|object|string $filename
 */
function mime_content_type($filename): string|false {}

const FILEINFO_NONE = 0;

const FILEINFO_SYMLINK = 2;

const FILEINFO_MIME = 1040;

const FILEINFO_MIME_TYPE = 16;

const FILEINFO_MIME_ENCODING = 1024;

const FILEINFO_DEVICES = 8;

const FILEINFO_CONTINUE = 32;

const FILEINFO_PRESERVE_ATIME = 128;

const FILEINFO_RAW = 256;

const FILEINFO_EXTENSION = 16777216;

#[Mago\AvailableSince(80200)]
const FILEINFO_APPLE = 2048;
