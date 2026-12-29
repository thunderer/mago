<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use PHPUnit\Event\Test;
use PHPUnit\Event\TestRunner;
use PHPUnit\Event\TestSuite;
use PHPUnit\Event\TestSuite\TestSuiteForTestClass;
use PHPUnit\Runner\Extension as Runner;
use PHPUnit\TextUI\Configuration\Configuration;

use function error_get_last;
use function file_put_contents;
use function fopen;
use function fwrite;
use function getmypid;
use function ini_set;
use function interface_exists;
use function json_encode;
use function register_shutdown_function;

use const E_COMPILE_ERROR;
use const E_CORE_ERROR;
use const E_ERROR;
use const E_PARSE;
use const E_RECOVERABLE_ERROR;
use const E_USER_ERROR;
use const JSON_INVALID_UTF8_SUBSTITUTE;
use const JSON_THROW_ON_ERROR;
use const JSON_UNESCAPED_SLASHES;

final class MutantExtension implements Runner\Extension
{
    private const JSON_FLAGS = JSON_THROW_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_SLASHES;

    private const FATAL_ERRORS = E_ERROR | E_PARSE | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR | E_RECOVERABLE_ERROR;

    /** @var resource */
    private static $channel;

    private static int $tests = 0;

    private static ?string $current = null;

    private static ?string $defect = null;

    private static ?string $class_defect = null;

    private static ?string $starting_class = null;

    private static ?int $process = null;

    private static bool $is_finished = false;

    private static Configuration $configuration;

    public function bootstrap(Configuration $configuration, Runner\Facade $facade, Runner\ParameterCollection $parameters): void
    {
        Run::close();

        $settings = Run::$settings;
        if ($settings['memory_limit'] !== null) {
            @ini_set('memory_limit', (string) $settings['memory_limit']);
        }

        self::$channel = FileWrapper::native(static fn() => fopen($settings['progress'], 'ab'));
        FileWrapper::markChildren();
        if ($settings['narrow']) {
            FileWrapper::narrow();
        }

        if ($settings['barrier'] !== null) {
            Barrier::connect($settings['barrier']['socket'], $settings['barrier']['leads']);
        }

        self::$configuration = $configuration;
        self::follow();
        register_shutdown_function(self::end(...));
        self::followHooks($facade);
        Run::$preparation?->register($configuration, $facade);
        $facade->registerSubscribers(
            new class implements TestRunner\ExecutionStartedSubscriber {
                public function notify(TestRunner\ExecutionStarted $event): void
                {
                    MutantExtension::write('started');
                }
            },
            new class implements TestSuite\StartedSubscriber {
                public function notify(TestSuite\Started $event): void
                {
                    $suite = $event->testSuite();
                    if ($suite instanceof TestSuiteForTestClass) {
                        MutantExtension::startClass($suite->className());
                    }
                }
            },
            new class implements Test\PreparationStartedSubscriber {
                public function notify(Test\PreparationStarted $event): void
                {
                    MutantExtension::count(Names::getId($event->test()));
                    MutantExtension::write(['test' => Names::getId($event->test())]);
                    MutantExtension::synchronize();
                }
            },
            new class implements Test\SkippedSubscriber {
                public function notify(Test\Skipped $event): void
                {
                    MutantExtension::count(Names::getId($event->test()));
                }
            },
            new class implements Test\FailedSubscriber {
                public function notify(Test\Failed $event): void
                {
                    MutantExtension::fail(Names::getId($event->test()));
                }
            },
            new class implements Test\ErroredSubscriber {
                public function notify(Test\Errored $event): void
                {
                    MutantExtension::fail(Names::getId($event->test()));
                }
            },
            new class implements Test\FinishedSubscriber {
                public function notify(Test\Finished $event): void
                {
                    MutantExtension::write('between');
                }
            },
            new class implements TestRunner\ExecutionFinishedSubscriber {
                public function notify(TestRunner\ExecutionFinished $event): void
                {
                    MutantExtension::finish();
                }
            },
        );
    }

    private static function followHooks(Runner\Facade $facade): void
    {
        if (interface_exists(Test\BeforeFirstTestMethodErroredSubscriber::class)) {
            $facade->registerSubscriber(new class implements Test\BeforeFirstTestMethodErroredSubscriber {
                public function notify(Test\BeforeFirstTestMethodErrored $event): void
                {
                    MutantExtension::failClass($event->testClassName());
                }
            });
        }

        if (interface_exists(Test\BeforeFirstTestMethodFailedSubscriber::class)) {
            $facade->registerSubscriber(new class implements Test\BeforeFirstTestMethodFailedSubscriber {
                public function notify(Test\BeforeFirstTestMethodFailed $event): void
                {
                    MutantExtension::failClass($event->testClassName());
                }
            });
        }
    }

    public static function follow(): void
    {
        self::$process = (int) getmypid();
    }

    public static function startClass(string $class): void
    {
        self::$starting_class = $class;
    }

    public static function count(string $test): void
    {
        if ($test !== self::$current) {
            self::$starting_class = null;
            self::$current = $test;
            ++self::$tests;
        }
    }

    public static function synchronize(): void
    {
        if (Run::$settings['barrier'] !== null) {
            Barrier::wait();
        }
    }

    public static function failClass(string $class): void
    {
        self::$class_defect ??= Names::getClass($class);
    }

    public static function fail(string $test): void
    {
        self::$defect ??= $test;
        if (Run::$settings['barrier'] !== null) {
            self::write(['failed' => $test]);
        }
    }

    /** @param string|array<string, string|array<string, string|bool|null>> $event */
    public static function write(string|array $event): void
    {
        fwrite(self::$channel, json_encode($event, self::JSON_FLAGS) . "\n");
    }

    public static function finish(): void
    {
        self::write('finished');
        self::$is_finished = true;

        $defect = self::$defect ?? self::$class_defect;
        $test = null;
        if ($defect === null) {
            FileWrapper::native(static fn() => require_once Run::CLASSES[Issues::class]);
            $test = Issues::findTest(self::$configuration);
        }

        $report = json_encode([
            'tests' => self::$tests,
            'defect' => $defect,
            'test' => $test,
        ], self::JSON_FLAGS);

        FileWrapper::native(static fn() => file_put_contents(Run::$settings['report'], $report));
    }

    private static function end(): void
    {
        if (self::$process !== getmypid()) {
            return;
        }

        $error = error_get_last();
        $is_fatal = $error !== null && ($error['type'] & self::FATAL_ERRORS) !== 0;
        if (self::$is_finished && !$is_fatal) {
            return;
        }

        self::write(['stopped' => [
            'fatal_error' => $is_fatal ? $error['message'] : null,
            'class' => self::$starting_class === null ? null : Names::getClass(self::$starting_class),
        ]]);
    }
}
