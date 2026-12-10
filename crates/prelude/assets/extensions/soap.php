<?php

namespace Soap {
    #[\Mago\AvailableSince(80400)]
    #[\Mago\NotCloneable]
    final class Url
    {
        private function __construct() {}
    }

    #[\Mago\AvailableSince(80400)]
    #[\Mago\NotCloneable]
    final class Sdl
    {
        private function __construct() {}
    }
}

namespace {
    #[Mago\AvailableUntil(80099)]
    class SoapClient
    {
        public function __construct(?string $wsdl, array $options = []) {}

        /** @tentative-return-type */
        public function __call(string $name, array $args): mixed {}

        /** @tentative-return-type */
        public function __soapCall(
            string $name,
            array $args,
            ?array $options = null,
            $inputHeaders = null,
            &$outputHeaders = null,
        ): mixed {}

        /** @tentative-return-type */
        public function __getLastRequest(): ?string {}

        /** @tentative-return-type */
        public function __getLastResponse(): ?string {}

        /** @tentative-return-type */
        public function __getLastRequestHeaders(): ?string {}

        /** @tentative-return-type */
        public function __getLastResponseHeaders(): ?string {}

        /** @tentative-return-type */
        public function __getFunctions(): ?array {}

        /** @tentative-return-type */
        public function __getTypes(): ?array {}

        /** @tentative-return-type */
        public function __getCookies(): array {}

        /** @tentative-return-type */
        public function __doRequest(
            string $request,
            string $location,
            string $action,
            int $version,
            bool $oneWay = false,
        ): ?string {}

        /** @tentative-return-type */
        public function __setCookie(string $name, ?string $value = null): void {}

        /** @tentative-return-type */
        public function __setLocation(?string $location = null): ?string {}

        /** @tentative-return-type */
        public function __setSoapHeaders($headers = null): bool {}
    }

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80599)]
    class SoapClient
    {
        private ?string $uri = null;

        private ?int $style = null;

        private ?int $use = null;

        private ?string $location = null;

        private bool $trace = false;

        private ?int $compression = null;

        #[Mago\AvailableUntil(80399)]
        private $sdl = null;

        #[Mago\AvailableSince(80400)]
        private ?Soap\Sdl $sdl = null;

        #[Mago\AvailableUntil(80399)]
        private $typemap = null;

        #[Mago\AvailableSince(80400)]
        private ?array $typemap = null;

        private $httpsocket = null;

        #[Mago\AvailableUntil(80399)]
        private $httpurl = null;

        #[Mago\AvailableSince(80400)]
        private ?Soap\Url $httpurl = null;

        private ?string $_login = null;

        private ?string $_password = null;

        private bool $_use_digest = false;

        private ?string $_digest = null;

        private ?string $_proxy_host = null;

        private ?int $_proxy_port = null;

        private ?string $_proxy_login = null;

        private ?string $_proxy_password = null;

        private bool $_exceptions = true;

        private ?string $_encoding = null;

        private ?array $_classmap = null;

        private ?int $_features = null;

        private int $_connection_timeout = 0;

        private $_stream_context = null;

        private ?string $_user_agent = null;

        private bool $_keep_alive = true;

        private ?int $_ssl_method = null;

        private int $_soap_version;

        private ?int $_use_proxy = null;

        private array $_cookies = [];

        private ?array $__default_headers = null;

        private ?SoapFault $__soap_fault = null;

        private ?string $__last_request = null;

        private ?string $__last_response = null;

        private ?string $__last_request_headers = null;

        private ?string $__last_response_headers = null;

        public function __construct(?string $wsdl, array $options = []) {}

        /** @tentative-return-type */
        public function __call(string $name, array $args): mixed {}

        /** @tentative-return-type */
        public function __soapCall(
            string $name,
            array $args,
            ?array $options = null,
            $inputHeaders = null,
            &$outputHeaders = null,
        ): mixed {}

        /** @tentative-return-type */
        public function __getLastRequest(): ?string {}

        /** @tentative-return-type */
        public function __getLastResponse(): ?string {}

        /** @tentative-return-type */
        public function __getLastRequestHeaders(): ?string {}

        /** @tentative-return-type */
        public function __getLastResponseHeaders(): ?string {}

        /** @tentative-return-type */
        public function __getFunctions(): ?array {}

        /** @tentative-return-type */
        public function __getTypes(): ?array {}

        /** @tentative-return-type */
        public function __getCookies(): array {}

        /** @tentative-return-type */
        public function __doRequest(
            string $request,
            string $location,
            string $action,
            int $version,
            bool $oneWay = false,
            #[Mago\AvailableSince(80500)] ?string $uriParserClass = null,
        ): ?string {}

        /** @tentative-return-type */
        public function __setCookie(string $name, ?string $value = null): void {}

        /** @tentative-return-type */
        public function __setLocation(?string $location = null): ?string {}

        /** @tentative-return-type */
        public function __setSoapHeaders($headers = null): bool {}
    }

    #[Mago\AvailableSince(80600)]
    #[Mago\NotCloneable]
    class SoapClient
    {
        private ?string $uri = null;

        private ?int $style = null;

        private ?int $use = null;

        private ?string $location = null;

        private bool $trace = false;

        private ?int $compression = null;

        private ?Soap\Sdl $sdl = null;

        private $httpsocket = null;

        private ?Soap\Url $httpurl = null;

        private ?string $_login = null;

        private ?string $_password = null;

        private bool $_use_digest = false;

        private ?string $_digest = null;

        private ?string $_proxy_host = null;

        private ?int $_proxy_port = null;

        private ?string $_proxy_login = null;

        private ?string $_proxy_password = null;

        private bool $_exceptions = true;

        private ?string $_encoding = null;

        private ?array $_classmap = null;

        private ?int $_features = null;

        private int $_connection_timeout = 0;

        private $_stream_context = null;

        private ?string $_user_agent = null;

        private bool $_keep_alive = true;

        private ?int $_ssl_method = null;

        private int $_soap_version;

        private ?int $_use_proxy = null;

        private array $_cookies = [];

        private ?array $__default_headers = null;

        private ?SoapFault $__soap_fault = null;

        private ?string $__last_request = null;

        private ?string $__last_response = null;

        private ?string $__last_request_headers = null;

        private ?string $__last_response_headers = null;

        private int $_keep_headers = 0;

        public function __construct(?string $wsdl, array $options = []) {}

        /** @tentative-return-type */
        public function __call(string $name, array $args): mixed {}

        /** @tentative-return-type */
        public function __soapCall(
            string $name,
            array $args,
            ?array $options = null,
            $inputHeaders = null,
            &$outputHeaders = null,
        ): mixed {}

        /** @tentative-return-type */
        public function __getLastRequest(): ?string {}

        /** @tentative-return-type */
        public function __getLastResponse(): ?string {}

        /** @tentative-return-type */
        public function __getLastRequestHeaders(): ?string {}

        /** @tentative-return-type */
        public function __getLastResponseHeaders(): ?string {}

        /** @tentative-return-type */
        public function __getFunctions(): ?array {}

        /** @tentative-return-type */
        public function __getTypes(): ?array {}

        /** @tentative-return-type */
        public function __getCookies(): array {}

        /** @tentative-return-type */
        public function __doRequest(
            string $request,
            string $location,
            string $action,
            int $version,
            bool $oneWay = false,
            ?string $uriParserClass = null,
        ): ?string {}

        /** @tentative-return-type */
        public function __setCookie(string $name, ?string $value = null): void {}

        /** @tentative-return-type */
        public function __setLocation(?string $location = null): ?string {}

        /** @tentative-return-type */
        public function __setSoapHeaders($headers = null): bool {}
    }

    class SoapVar
    {
        public int $enc_type;

        public mixed $enc_value;

        public ?string $enc_stype;

        public ?string $enc_ns;

        public ?string $enc_name;

        public ?string $enc_namens;

        public function __construct(
            mixed $data,
            ?int $encoding,
            ?string $typeName = null,
            ?string $typeNamespace = null,
            ?string $nodeName = null,
            ?string $nodeNamespace = null,
        ) {}
    }

    #[Mago\AvailableUntil(80099)]
    class SoapServer
    {
        public function __construct(?string $wsdl, array $options = []) {}

        /** @tentative-return-type */
        public function setPersistence(int $mode): void {}

        /** @tentative-return-type */
        public function setClass(string $class, mixed ...$args): void {}

        /** @tentative-return-type */
        public function setObject(object $object): void {}

        /** @tentative-return-type */
        public function addFunction($functions): void {}

        /** @tentative-return-type */
        public function getFunctions(): array {}

        /** @tentative-return-type */
        public function handle(?string $request = null): void {}

        /** @tentative-return-type */
        public function fault(
            string $code,
            string $string,
            string $actor = '',
            mixed $details = null,
            string $name = '',
            #[Mago\AvailableSince(80500)] string $lang = '',
        ): void {}

        /** @tentative-return-type */
        public function addSoapHeader(SoapHeader $header): void {}
    }

    #[Mago\AvailableSince(80100)]
    #[Mago\AvailableUntil(80199)]
    class SoapServer
    {
        private $service;

        private ?SoapFault $__soap_fault = null;

        public function __construct(?string $wsdl, array $options = []) {}

        /** @tentative-return-type */
        public function setPersistence(int $mode): void {}

        /** @tentative-return-type */
        public function setClass(string $class, mixed ...$args): void {}

        /** @tentative-return-type */
        public function setObject(object $object): void {}

        /** @tentative-return-type */
        public function addFunction($functions): void {}

        /** @tentative-return-type */
        public function getFunctions(): array {}

        /** @tentative-return-type */
        public function handle(?string $request = null): void {}

        /** @tentative-return-type */
        public function fault(
            string $code,
            string $string,
            string $actor = '',
            mixed $details = null,
            string $name = '',
            #[Mago\AvailableSince(80500)] string $lang = '',
        ): void {}

        /** @tentative-return-type */
        public function addSoapHeader(SoapHeader $header): void {}
    }

    #[Mago\AvailableSince(80200)]
    #[Mago\NotCloneable]
    class SoapServer
    {
        private ?SoapFault $__soap_fault = null;

        public function __construct(?string $wsdl, array $options = []) {}

        /** @tentative-return-type */
        public function setPersistence(int $mode): void {}

        /** @tentative-return-type */
        public function setClass(string $class, mixed ...$args): void {}

        /** @tentative-return-type */
        public function setObject(object $object): void {}

        /** @tentative-return-type */
        public function addFunction($functions): void {}

        /** @tentative-return-type */
        public function getFunctions(): array {}

        /** @tentative-return-type */
        public function handle(?string $request = null): void {}

        /** @tentative-return-type */
        public function fault(
            string $code,
            string $string,
            string $actor = '',
            mixed $details = null,
            string $name = '',
            #[Mago\AvailableSince(80500)] string $lang = '',
        ): void {}

        /** @tentative-return-type */
        public function addSoapHeader(SoapHeader $header): void {}

        #[Mago\AvailableSince(80400)]
        public function __getLastResponse(): ?string {}
    }

    class SoapFault extends Exception
    {
        public ?string $faultcode;

        /**
         * @var string
         */
        public string $faultstring;

        public ?string $faultactor;

        public mixed $detail;

        public mixed $headerfault;

        public ?string $faultcodens;

        public ?string $_name;

        #[Mago\AvailableSince(80500)]
        public string $lang = '';

        public function __construct(
            array|string|null $code,
            string $string,
            ?string $actor = null,
            mixed $details = null,
            ?string $name = null,
            mixed $headerFault = null,
            #[Mago\AvailableSince(80500)] string $lang = '',
        ) {}

        public function __toString(): string {}
    }

    class SoapParam
    {
        public string $param_name;

        public mixed $param_data;

        public function __construct(mixed $data, string $name) {}
    }

    class SoapHeader
    {
        public string $namespace;

        public string $name;

        public mixed $data;

        public bool $mustUnderstand;

        public string|int|null $actor;

        public function __construct(
            string $namespace,
            string $name,
            mixed $data = null,
            bool $mustUnderstand = false,
            string|int|null $actor = null,
        ) {}
    }

    /**
     * Set whether to use the SOAP error handler
     * @link https://php.net/manual/en/function.use-soap-error-handler.php
     * @param bool $enable [optional] <p>
     * Set to <b>TRUE</b> to send error details to clients.
     * </p>
     * @return bool the original value.
     */
    function use_soap_error_handler(bool $enable = true): bool {}

    /**
     * Checks if a SOAP call has failed
     * @link https://php.net/manual/en/function.is-soap-fault.php
     * @param mixed $object <p>
     * The object to test.
     * </p>
     * @return bool This will return <b>TRUE</b> on error, and <b>FALSE</b> otherwise.
     */
    function is_soap_fault(mixed $object): bool {}

    const SOAP_1_1 = 1;

    const SOAP_1_2 = 2;

    const SOAP_PERSISTENCE_SESSION = 1;

    const SOAP_PERSISTENCE_REQUEST = 2;

    #[Deprecated(since: '8.4')]
    const SOAP_FUNCTIONS_ALL = 999;

    const SOAP_ENCODED = 1;

    const SOAP_LITERAL = 2;

    const SOAP_RPC = 1;

    const SOAP_DOCUMENT = 2;

    const SOAP_ACTOR_NEXT = 1;

    const SOAP_ACTOR_NONE = 2;

    const SOAP_ACTOR_UNLIMATERECEIVER = 3;

    const SOAP_COMPRESSION_ACCEPT = 32;

    const SOAP_COMPRESSION_GZIP = 0;

    const SOAP_COMPRESSION_DEFLATE = 16;

    const SOAP_AUTHENTICATION_BASIC = 0;

    const SOAP_AUTHENTICATION_DIGEST = 1;

    const UNKNOWN_TYPE = 999998;

    const XSD_STRING = 101;

    const XSD_BOOLEAN = 102;

    const XSD_DECIMAL = 103;

    const XSD_FLOAT = 104;

    const XSD_DOUBLE = 105;

    const XSD_DURATION = 106;

    const XSD_DATETIME = 107;

    const XSD_TIME = 108;

    const XSD_DATE = 109;

    const XSD_GYEARMONTH = 110;

    const XSD_GYEAR = 111;

    const XSD_GMONTHDAY = 112;

    const XSD_GDAY = 113;

    const XSD_GMONTH = 114;

    const XSD_HEXBINARY = 115;

    const XSD_BASE64BINARY = 116;

    const XSD_ANYURI = 117;

    const XSD_QNAME = 118;

    const XSD_NOTATION = 119;

    const XSD_NORMALIZEDSTRING = 120;

    const XSD_TOKEN = 121;

    const XSD_LANGUAGE = 122;

    const XSD_NMTOKEN = 123;

    const XSD_NAME = 124;

    const XSD_NCNAME = 125;

    const XSD_ID = 126;

    const XSD_IDREF = 127;

    const XSD_IDREFS = 128;

    const XSD_ENTITY = 129;

    const XSD_ENTITIES = 130;

    const XSD_INTEGER = 131;

    const XSD_NONPOSITIVEINTEGER = 132;

    const XSD_NEGATIVEINTEGER = 133;

    const XSD_LONG = 134;

    const XSD_INT = 135;

    const XSD_SHORT = 136;

    const XSD_BYTE = 137;

    const XSD_NONNEGATIVEINTEGER = 138;

    const XSD_UNSIGNEDLONG = 139;

    const XSD_UNSIGNEDINT = 140;

    const XSD_UNSIGNEDSHORT = 141;

    const XSD_UNSIGNEDBYTE = 142;

    const XSD_POSITIVEINTEGER = 143;

    const XSD_NMTOKENS = 144;

    const XSD_ANYTYPE = 145;

    const XSD_ANYXML = 147;

    const APACHE_MAP = 200;

    const SOAP_ENC_OBJECT = 301;

    const SOAP_ENC_ARRAY = 300;

    const XSD_1999_TIMEINSTANT = 401;

    const XSD_NAMESPACE = 'http://www.w3.org/2001/XMLSchema';

    const XSD_1999_NAMESPACE = 'http://www.w3.org/1999/XMLSchema';

    const SOAP_SINGLE_ELEMENT_ARRAYS = 1;

    const SOAP_WAIT_ONE_WAY_CALLS = 2;

    const SOAP_USE_XSI_ARRAY_TYPE = 4;

    const WSDL_CACHE_NONE = 0;

    const WSDL_CACHE_DISK = 1;

    const WSDL_CACHE_MEMORY = 2;

    const WSDL_CACHE_BOTH = 3;

    const SOAP_SSL_METHOD_TLS = 0;

    const SOAP_SSL_METHOD_SSLv2 = 1;

    const SOAP_SSL_METHOD_SSLv3 = 2;

    const SOAP_SSL_METHOD_SSLv23 = 3;
}
