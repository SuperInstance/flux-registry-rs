use flux_registry_cli_lib::policy::Policy;
use flux_registry_cli_lib::store::PolicyStore;
use flux_registry_cli_lib::vm::FluxMiniVm;

fn policy(name: &str, bytecode: &str, hash: &str) -> Policy {
    serde_json::from_value(serde_json::json!({
        "name": name, "version": "1", "description": "d",
        "bytecode": bytecode, "bytecode_hash": hash
    }))
    .unwrap()
}

#[test]
fn names_cannot_leave_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let store = PolicyStore::with_dir(dir.path().join("policies"));
    let outside = dir.path().join("victim.json");
    std::fs::write(&outside, "{}").unwrap();
    for name in ["../victim", "..", "", "a/b", "a\\b", "/etc/x", ".hidden"] {
        assert!(store.save(&policy(name, "MQ==", "")).is_err(), "{name}");
        assert!(!store.remove(name), "{name}");
        assert!(!store.is_installed(name), "{name}");
        assert!(store.get(name).is_err(), "{name}");
    }
    assert!(outside.exists());
}

#[test]
fn a_wrong_hash_is_refused() {
    // bytecode is the single byte HALT
    let good = "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb";
    let p = policy("x", "YQ==", good); // "a": the published SHA-256 test vector
    assert_eq!(p.verified_bytecode().unwrap(), (b"a".to_vec(), true));
    assert!(policy("x", "MQ==", good).verified_bytecode().is_err());
    assert!(!policy("x", "MQ==", "").verified_bytecode().unwrap().1);
}

#[test]
fn a_run_that_did_not_finish_properly_faults() {
    let cases: &[&[u8]] = &[
        &[],
        &[0x00],                      // no HALT
        &[0x30, 0x00],                // JMP 0 until the step limit
        &[0x1E, 0x31],                // CHECK_RANGE: not implemented
        &[0x02, 0x31],                // POP on an empty stack
        &[0x45, 1, 0],                // truncated operand
        &[0x01, 0x03, 1, 1, 1, 0x31], // no such PUSH size
        &[0x30, 0x63, 0x31],          // jump outside the program
        b"FLX0\x09\x00\x31",          // body shorter than announced
    ];
    for code in cases {
        assert!(FluxMiniVm::new(code, 50).run().fault.is_some(), "{code:?}");
    }
    // a huge declared step limit must not mean a huge run or stack
    let grow: &[u8] = &[0x43, 1, 0x30, 0x00];
    let r = FluxMiniVm::new(grow, u64::MAX).run();
    assert!(r.fault.is_some() && r.stack_depth <= 1024);
}

#[test]
fn overflow_in_add_sub_and_mul_is_a_fault() {
    // PUSH_I32 a, PUSH_I32 b, op, HALT
    for (a, op, b) in [
        (i32::MAX, 0x0A, 1),
        (i32::MIN, 0x0B, 1),
        (i32::MAX, 0x0C, 2),
    ] {
        let mut code = vec![0x45];
        code.extend(i32::to_le_bytes(a));
        code.push(0x45);
        code.extend(i32::to_le_bytes(b));
        code.extend([op, 0x31]);
        let result = flux_registry_cli_lib::vm::FluxMiniVm::new(&code, 10).run();
        assert!(
            result.fault.is_some(),
            "opcode {op:#x} wrapped: {result:?}"
        );
    }
}
