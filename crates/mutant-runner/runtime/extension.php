<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use PHPUnit\Event\Code\Test as TestCode;
use PHPUnit\Event\Code\TestMethod;
use PHPUnit\Event\Test;
use PHPUnit\Event\TestRunner;
use PHPUnit\Event\TestSuite;
use PHPUnit\Metadata\DependsOnMethod;
use PHPUnit\Runner\Extension as Runner;
use PHPUnit\TextUI\Configuration\Configuration;

final class Extension implements Runner\Extension
{
    /** @var array<string, array<string, list<array{string, ?string}>>> */
    private static array $dependencies = [];

    public function bootstrap(Configuration $configuration, Runner\Facade $facade, Runner\ParameterCollection $parameters): void
    {
        Run::close();
        Probe::record();
        FileWrapper::narrow();

        $facade->registerSubscribers(
            new class implements TestRunner\ExecutionStartedSubscriber {
                public function notify(TestRunner\ExecutionStarted $event): void
                {
                    Probe::beginExecution();
                }
            },
            new class implements Test\PreparationStartedSubscriber {
                public function notify(Test\PreparationStarted $event): void
                {
                    Probe::beginTest(...Extension::describe($event->test()));
                }
            },
            new class implements Test\PassedSubscriber {
                public function notify(Test\Passed $event): void
                {
                    Extension::mark($event->test(), 'passed');
                }
            },
            new class implements Test\FailedSubscriber {
                public function notify(Test\Failed $event): void
                {
                    Extension::mark($event->test(), 'failed');
                }
            },
            new class implements Test\ErroredSubscriber {
                public function notify(Test\Errored $event): void
                {
                    Extension::mark($event->test(), 'errored');
                }
            },
            new class implements Test\SkippedSubscriber {
                public function notify(Test\Skipped $event): void
                {
                    Extension::mark($event->test(), 'skipped');
                }
            },
            new class implements Test\MarkedIncompleteSubscriber {
                public function notify(Test\MarkedIncomplete $event): void
                {
                    Extension::mark($event->test(), 'incomplete');
                }
            },
            new class implements Test\FinishedSubscriber {
                public function notify(Test\Finished $event): void
                {
                    Probe::finishTest(...Extension::describe($event->test()));
                }
            },
            new class implements TestSuite\FinishedSubscriber {
                public function notify(TestSuite\Finished $event): void
                {
                    Probe::finishSuite($event->testSuite()->isForTestClass());
                }
            },
            new class implements TestRunner\ExecutionFinishedSubscriber {
                public function notify(TestRunner\ExecutionFinished $event): void
                {
                    Probe::finishExecution();
                }
            },
        );
    }

    /** @return array{string, string, ?string, ?string, list<array{string, ?string}>} */
    public static function describe(TestCode $test): array
    {
        if (!$test instanceof TestMethod) {
            return [Names::getId($test), $test->file(), null, null, []];
        }

        $class = $test->className();
        $method = $test->methodName();
        self::$dependencies[$class][$method] ??= self::findDependencies($test);

        return [
            Names::getId($test),
            Names::getFile($class),
            Names::getClass($class),
            Names::getMethod($class, $method),
            self::$dependencies[$class][$method],
        ];
    }

    /** @return list<array{string, ?string}> */
    private static function findDependencies(TestMethod $test): array
    {
        $dependencies = [];
        foreach ($test->metadata()->isDepends() as $dependency) {
            $class = $dependency->className();
            $dependencies[] = [
                Names::getClass($class),
                $dependency instanceof DependsOnMethod ? Names::getMethod($class, $dependency->methodName()) : null,
            ];
        }

        return $dependencies;
    }

    public static function mark(TestCode $test, string $status): void
    {
        $description = self::describe($test);

        Probe::mark($status, ...$description);
    }
}
