<?php

namespace {
    use FFI\CData;
    use FFI\CType;
    use FFI\ParserException;

    #[Mago\NotCloneable]
    final class FFI
    {
        public const int __BIGGEST_ALIGNMENT__ = 16;

        private function __construct() {}

        /**
         * @param string $code
         * @param string|null $lib
         *
         * @throws ParserException
         */
        public static function cdef(string $code = '', ?string $lib = null): FFI {}

        /**
         * @param string $filename
         *
         * @return FFI|null
         */
        public static function load(string $filename): ?FFI {}

        public static function scope(string $name): FFI {}

        /**
         * @param string|CType $type
         *
         * @throws ParserException
         */
        #[Mago\AvailableUntil(80399)]
        public static function new(CType|string $type, bool $owned = true, bool $persistent = false): ?CData {}

        /**
         * @param string|CType $type
         *
         * @throws ParserException
         */
        #[Mago\AvailableSince(80400)]
        public static function new(CType|string $type, bool $owned = true, bool $persistent = false): CData {}

        public static function free(CData $ptr): void {}

        /**
         * @param CType|string $type
         * @param CData|int|float|bool|null $ptr
         */
        #[Mago\AvailableUntil(80399)]
        public static function cast(FFI\CType|string $type, $ptr): ?CData {}

        /**
         * @param CType|string $type
         * @param CData|int|float|bool|null $ptr
         */
        #[Mago\AvailableSince(80400)]
        public static function cast(FFI\CType|string $type, $ptr): CData {}

        #[Mago\AvailableUntil(80399)]
        public static function type(string $type): ?CType {}

        #[Mago\AvailableSince(80400)]
        public static function type(string $type): CType {}

        public static function typeof(CData $ptr): CType {}

        /**
         * @param list<int> $dimensions
         */
        public static function arrayType(CType $type, array $dimensions): CType {}

        public static function addr(CData $ptr): CData {}

        /**
         * @param CData|CType $ptr
         */
        public static function sizeof(FFI\CData|FFI\CType $ptr): int {}

        /**
         * @param CData|CType $ptr
         */
        public static function alignof(FFI\CData|FFI\CType $ptr): int {}

        /**
         * @param CData|string $from
         */
        public static function memcpy(CData $to, $from, int $size): void {}

        /**
         * @param CData|string $ptr1
         * @param CData|string $ptr2
         */
        public static function memcmp($ptr1, $ptr2, int $size): int {}

        public static function memset(CData $ptr, int $value, int $size): void {}

        public static function string(CData $ptr, ?int $size = null): string {}

        public static function isNull(CData $ptr): bool {}
    }
}

namespace FFI {
    use Error;

    class Exception extends Error {}

    final class ParserException extends Exception {}

    final class CData
    {
        private function __construct() {}
    }

    #[\Mago\NotCloneable]
    final class CType
    {
        private function __construct() {}

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_VOID = 0;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_FLOAT = 1;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_DOUBLE = 2;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_LONGDOUBLE = 3;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_UINT8 = 4;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_SINT8 = 5;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_UINT16 = 6;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_SINT16 = 7;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_UINT32 = 8;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_SINT32 = 9;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_UINT64 = 10;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_SINT64 = 11;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_ENUM = 12;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_BOOL = 13;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_CHAR = 14;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_POINTER = 15;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_FUNC = 16;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_ARRAY = 17;

        #[\Mago\AvailableSince(80100)]
        public const int TYPE_STRUCT = 18;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_CONST = 1;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_INCOMPLETE_TAG = 2;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_VARIADIC = 4;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_INCOMPLETE_ARRAY = 8;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_VLA = 16;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_UNION = 32;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_PACKED = 64;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_MS_STRUCT = 128;

        #[\Mago\AvailableSince(80100)]
        public const int ATTR_GCC_STRUCT = 256;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_DEFAULT = 0;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_CDECL = 1;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_FASTCALL = 2;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_THISCALL = 3;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_STDCALL = 4;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_PASCAL = 5;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_REGISTER = 6;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_MS = 7;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_SYSV = 8;

        #[\Mago\AvailableSince(80100)]
        public const int ABI_VECTORCALL = 9;

        public function getName(): string {}

        #[\Mago\AvailableSince(80100)]
        public function getKind(): int {}

        #[\Mago\AvailableSince(80100)]
        public function getSize(): int {}

        #[\Mago\AvailableSince(80100)]
        public function getAlignment(): int {}

        #[\Mago\AvailableSince(80100)]
        public function getAttributes(): int {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getEnumKind(): int {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getArrayElementType(): CType {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getArrayLength(): int {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getPointerType(): CType {}

        /**
         * @return list<string>
         *
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getStructFieldNames(): array {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getStructFieldOffset(string $name): int {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getStructFieldType(string $name): CType {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getFuncABI(): int {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getFuncReturnType(): CType {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getFuncParameterCount(): int {}

        /**
         * @throws Exception
         */
        #[\Mago\AvailableSince(80100)]
        public function getFuncParameterType(int $index): CType {}
    }
}
