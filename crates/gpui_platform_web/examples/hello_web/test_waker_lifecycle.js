const state = {
    pending: 0,
    maximumPending: 0,
};
window.wakerLifecycleTest = state;
const waitAsync = Atomics.waitAsync;
Atomics.waitAsync = function (view, index, value, timeout) {
    const result = waitAsync.call(this, view, index, value, timeout);
    // The dispatcher waits on a one-element view; the task executor uses a
    // whole-memory view. Observe only this fixture's production dispatcher.
    if (view.length === 1 && result.async) {
        state.pending++;
        state.maximumPending = Math.max(state.maximumPending, state.pending);
        result.value.then(
            () => state.pending--,
            () => state.pending--,
        );
    }
    return result;
};
const tick = () => new Promise(resolve => setTimeout(resolve, 0));
const check = (condition, message) => {
    if (!condition) throw new Error(message);
};
const until = async predicate => {
    const deadline = performance.now() + 15000;
    while (!predicate()) {
        if (performance.now() >= deadline) throw new Error("Foreground wake deadline expired");
        await tick();
    }
};

try {
    const bindings = await import("./waker-lifecycle-test.js");
    await bindings.default();
    const disposable = new bindings.WakerLifecycle();
    disposable.post(1);
    await until(() => disposable.delivered() === 1 && state.pending === 1);
    disposable.free();
    // Dispatch before the notified continuation can settle. A stale listener
    // must not revive the dispatcher whose executors were just disposed.
    dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
    dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
    await until(() => state.pending === 0);
    check(state.pending === 0, "Disposed dispatcher retained or restarted its waiter");

    const fixture = new bindings.WakerLifecycle();
    const pulse = async count => {
        const target = fixture.delivered() + count;
        fixture.post(count);
        await until(() => fixture.delivered() === target);
        await until(() => state.pending === 1);
    };
    await pulse(64);

    const before = fixture.delivered();
    const submitted = fixture.submitted() + 64;
    dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
    await until(() => state.pending === 0);
    check(state.pending === 0, "Hidden document retained its dispatcher wait");
    fixture.post(64);
    await until(() => fixture.submitted() === submitted);
    await tick();
    check(fixture.delivered() === before, "Hidden document drained foreground work");

    dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
    dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
    await until(() => fixture.delivered() === submitted);
    await until(() => state.pending === 1);
    await pulse(64);
    check(state.pending === 1, "Restore created duplicate dispatcher waits");

    // No await between hide/show: pageshow finds the old loop still running.
    // Its notified continuation must keep serving work, not lose a wake or
    // race a second loop into registering another native waiter.
    fixture.post(64);
    dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
    dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
    dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true }));
    await until(() => fixture.delivered() === 256 && state.pending === 1);
    check(fixture.submitted() === 256, "Rapid restore lost background submissions");
    check(fixture.delivered() === 256, "Foreground work was lost or duplicated");
    check(state.maximumPending === 1, "More than one dispatcher waiter was active");
    state.result = { delivered: fixture.delivered(), pending: state.pending };
} catch (error) {
    state.error = String(error);
    console.error(error);
}
