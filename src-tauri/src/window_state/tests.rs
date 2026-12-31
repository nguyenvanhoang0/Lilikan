//! Nghiệm thu P-F23: cỡ và chỗ đứng của cửa sổ chính, thử ở hàm thuần và ở tệp nhớ.

use serde_json::Value;
use tauri::test::mock_builder;

use super::*;

/// Màn hình 1.920 × 1.080 ở 100%, thanh tác vụ 48 px.
fn desktop() -> Screen {
    Screen {
        name: Some(r"\\.\DISPLAY1".into()),
        scale: 1.0,
        primary: true,
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1032.0,
    }
}

/// Màn hình phụ bên phải.
fn second() -> Screen {
    Screen {
        name: Some(r"\\.\DISPLAY2".into()),
        primary: false,
        x: 1920.0,
        ..desktop()
    }
}

/// Màn hình có vùng làm việc `width` × `height` px lô-gic ở tỉ lệ `scale`.
fn scaled(scale: f64, width: f64, height: f64) -> Screen {
    Screen {
        scale,
        width: width * scale,
        height: height * scale,
        ..desktop()
    }
}

fn seen(screen: &Screen, x: f64, y: f64, width: f64, height: f64) -> Observation {
    Observation {
        visible: true,
        minimized: false,
        maximized: false,
        fullscreen: false,
        x,
        y,
        width,
        height,
        screen: screen.clone(),
    }
}

fn opened(saved: Option<&Remembered>, screens: &[Screen]) -> Placement {
    place(saved, screens, &limits().unwrap()).unwrap()
}

/// Cả cửa sổ nằm trong vùng làm việc của màn hình được chọn.
fn assert_inside(placement: &Placement) {
    let (x, y) = placement.position();
    let (width, height) = placement.size();
    let screen = &placement.screen;
    assert!(x >= screen.x && y >= screen.y, "{placement:?}");
    assert!(x + width <= screen.x + screen.width, "{placement:?}");
    assert!(y + height <= screen.y + screen.height, "{placement:?}");
}

#[test]
fn f23_config_hides_the_window_and_leaves_the_minimum_to_the_adapter() {
    // Ca 1, 6: cửa sổ dựng ẩn; ghi cứng mức nhỏ nhất ở đây sẽ sai ở màn hình thấp.
    let config: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let window = &config["app"]["windows"][0];
    assert_eq!(window["visible"], false);
    assert!(window.get("minWidth").is_none() && window.get("minHeight").is_none());

    let limits = limits().unwrap();
    assert_eq!((limits.first_width, limits.first_height), (1280.0, 800.0));
    assert_eq!((limits.min_width, limits.min_height), (800.0, 620.0));
}

#[test]
fn f23_first_open_is_centered_at_the_default_size() {
    // Ca 1.
    let first = opened(None, &[second(), desktop()]);
    assert_eq!(first.position(), (320.0, 116.0));
    assert_eq!(first.size(), (1280.0, 800.0));
    assert!(!first.normal.maximized);

    // Vừa khít vùng làm việc thì chưa cần phóng to.
    let exact = opened(None, &[scaled(1.0, 1280.0, 800.0)]);
    assert_eq!(exact.size(), (1280.0, 800.0));
    assert!(!exact.normal.maximized);
}

#[test]
fn f23_first_open_on_a_small_work_area_is_maximized_over_a_fitting_size() {
    // Ca 2: 1.920 × 1.080 ở 150%, và 1.366 × 768 ở 125%.
    for (screen, size) in [
        (scaled(1.5, 1280.0, 672.0), (1920.0, 1008.0)),
        (scaled(1.25, 1092.8, 566.4), (1366.0, 708.0)),
        (scaled(1.0, 1920.0, 799.0), (1280.0, 799.0)),
        (scaled(1.0, 1279.0, 1000.0), (1279.0, 800.0)),
    ] {
        let first = opened(None, &[screen]);
        assert!(first.normal.maximized);
        assert_eq!(first.size(), size);
        assert_inside(&first);
    }
}

#[test]
fn f23_reopens_exactly_where_it_was_closed() {
    // Ca 3, 7b: hai màn hình, tỉ lệ khác nhau, ghép nửa màn hình, lấn mép nhưng còn nắm được tiêu đề.
    let high = Screen {
        scale: 1.25,
        ..second()
    };
    let left = Screen {
        x: -1920.0,
        ..second()
    };
    for (screens, at, (x, y, width, height)) in [
        ([desktop(), second()], 0, (100.0, 80.0, 1400.0, 900.0)),
        ([desktop(), second()], 1, (2017.0, 33.0, 1501.0, 777.0)),
        ([desktop(), high], 1, (2017.0, 33.0, 1501.0, 877.0)),
        ([desktop(), left], 1, (-1800.0, 40.0, 1000.0, 700.0)),
        ([desktop(), second()], 0, (960.0, 0.0, 960.0, 1032.0)),
        ([desktop(), second()], 0, (-300.0, 200.0, 1000.0, 1000.0)),
        ([desktop(), second()], 1, (1500.0, 200.0, 1300.0, 700.0)),
    ] {
        let saved = observe(None, &seen(&screens[at], x, y, width, height)).unwrap();
        let text = serde_json::to_vec(&saved).unwrap();
        let saved = serde_json::from_slice(&text).unwrap();
        let again = opened(Some(&saved), &screens);
        assert_eq!(again.position(), (x, y));
        assert_eq!(again.size(), (width, height));
        assert_eq!(again.normal, saved);
    }
}

#[test]
fn f23_maximized_keeps_the_last_normal_size_underneath() {
    // Ca 4: phóng to chỉ đổi cờ; sang màn hình khác khi đang phóng to thì mở lại ở màn hình đó.
    let screens = [desktop(), second()];
    let normal = observe(None, &seen(&screens[0], 100.0, 80.0, 1400.0, 900.0));
    let maximized = |screen: &Screen| Observation {
        maximized: true,
        ..seen(screen, screen.x, screen.y, screen.width, screen.height)
    };
    let saved = observe(normal.as_ref(), &maximized(&screens[0]));
    let again = opened(saved.as_ref(), &screens);
    assert!(again.normal.maximized);
    assert_eq!(again.position(), (100.0, 80.0));
    assert_eq!(again.size(), (1400.0, 900.0));

    let moved = observe(saved.as_ref(), &maximized(&screens[1]));
    let again = opened(moved.as_ref(), &screens);
    assert!(again.normal.maximized);
    assert_eq!(again.position(), (2020.0, 80.0));

    // Thu gọn rồi đóng thì lần sau không phóng to.
    let restored = observe(
        saved.as_ref(),
        &seen(&screens[0], 100.0, 80.0, 1400.0, 900.0),
    );
    assert!(!restored.unwrap().maximized);
}

#[test]
fn f23_a_resize_right_before_maximizing_or_minimizing_is_kept() {
    // Ca 4, 7: đổi cỡ rồi phóng to hay thu nhỏ trong lúc chờ 500 ms.
    let old = observe(None, &seen(&desktop(), 100.0, 80.0, 1400.0, 900.0));
    let resized = observe_in_motion(old.as_ref(), &seen(&desktop(), 200.0, 90.0, 1000.0, 700.0));
    let minimized = Observation {
        minimized: true,
        ..seen(&desktop(), -32000.0, -32000.0, 0.0, 0.0)
    };
    let again = opened(
        observe_in_motion(resized.as_ref(), &minimized).as_ref(),
        &[desktop()],
    );
    assert_eq!(again.position(), (200.0, 90.0));
    assert_eq!(again.size(), (1000.0, 700.0));

    // `Moved` của lượt phóng to tới trước cờ phóng to; thanh tác vụ tự ẩn chừa 1 px.
    for height in [1032.0, 1031.0] {
        let covering = seen(&desktop(), 0.0, 0.0, 1920.0, height);
        let moved = observe_in_motion(resized.as_ref(), &covering);
        assert_eq!(moved, resized);
        let maximized = Observation {
            maximized: true,
            ..covering
        };
        let again = opened(
            observe_in_motion(moved.as_ref(), &maximized).as_ref(),
            &[desktop()],
        );
        assert!(again.normal.maximized);
        assert_eq!(again.position(), (200.0, 90.0));
        assert_eq!(again.size(), (1000.0, 700.0));
    }

    // Tác giả tự kéo phủ kín màn hình thì lượt đọc khi đã yên vẫn nhớ.
    let covering = seen(&desktop(), 0.0, 0.0, 1920.0, 1032.0);
    assert_eq!(observe(resized.as_ref(), &covering).unwrap().width, 1920.0);
}

#[test]
fn f23_a_missing_monitor_or_new_scale_brings_the_window_inside_a_screen() {
    // Ca 5: rút màn hình phụ, đổi tỉ lệ, đổi độ phân giải, cửa sổ rơi ngoài tầm với.
    let on_second = observe(None, &seen(&second(), 2600.0, 300.0, 1200.0, 700.0)).unwrap();
    let unplugged = opened(Some(&on_second), &[desktop()]);
    assert_eq!(unplugged.size(), (1200.0, 700.0));
    assert_eq!(unplugged.normal.monitor, desktop().name);
    assert_inside(&unplugged);

    let large = observe(None, &seen(&desktop(), 100.0, 80.0, 1400.0, 900.0)).unwrap();
    for (screen, size) in [
        (scaled(1.5, 1280.0, 672.0), (1920.0, 1008.0)),
        (scaled(1.25, 1536.0, 816.0), (1750.0, 1020.0)),
        (scaled(1.0, 1366.0, 720.0), (1366.0, 720.0)),
    ] {
        let again = opened(Some(&large), &[screen]);
        assert_eq!(again.size(), size);
        assert!(!again.normal.maximized);
        assert_inside(&again);
    }

    // Dải tiêu đề nằm trên mép, dưới thanh tác vụ, hay chỉ còn ba nút khung thì kéo vào trong.
    for (x, y) in [
        (100.0, -20.0),
        (100.0, 1000.0),
        (1890.0, 100.0),
        (-1200.0, 100.0),
    ] {
        let lost = observe(None, &seen(&desktop(), x, y, 1300.0, 800.0)).unwrap();
        assert_inside(&opened(Some(&lost), &[desktop()]));
    }

    // Đang phóng to mà mất màn hình: vẫn phóng to, cỡ thường bên dưới hợp lệ.
    let maximized = Remembered {
        maximized: true,
        ..on_second
    };
    let again = opened(Some(&maximized), &[scaled(1.5, 1280.0, 672.0)]);
    assert!(again.normal.maximized);
    assert_inside(&again);
}

#[test]
fn f23_minimum_never_exceeds_the_work_area() {
    // Ca 6.
    let limits = limits().unwrap();
    assert_eq!(minimum(&desktop(), &limits), (800.0, 620.0));
    assert_eq!(
        minimum(&scaled(1.5, 1280.0, 672.0), &limits),
        (800.0, 620.0)
    );
    let (width, height) = minimum(&scaled(1.25, 1093.0, 566.0), &limits);
    assert_eq!((width, height), (800.0, 566.0));

    // Tệp nhớ cỡ dưới mức nhỏ nhất thì mở ở mức nhỏ nhất.
    let tiny = observe(None, &seen(&desktop(), 10.0, 10.0, 300.0, 200.0));
    assert_eq!(opened(tiny.as_ref(), &[desktop()]).size(), (800.0, 620.0));
}

#[test]
fn f23_minimized_hidden_and_fullscreen_windows_are_not_remembered() {
    // Ca 7: Windows đưa cửa sổ thu nhỏ về -32.000 với cỡ 0; cửa sổ chưa hiện còn mang cỡ lúc dựng.
    let normal = observe(None, &seen(&desktop(), 100.0, 80.0, 1400.0, 900.0));
    let away = seen(&desktop(), -32000.0, -32000.0, 160.0, 28.0);
    let empty = seen(&desktop(), 100.0, 80.0, 0.0, 0.0);
    let minimized = Observation {
        minimized: true,
        ..seen(&desktop(), -32000.0, -32000.0, 0.0, 0.0)
    };
    let hidden = Observation {
        visible: false,
        ..seen(&desktop(), 50.0, 50.0, 800.0, 600.0)
    };
    let fullscreen = Observation {
        fullscreen: true,
        ..seen(&desktop(), 0.0, 0.0, 1920.0, 1080.0)
    };
    for state in [&away, &empty, &minimized, &hidden, &fullscreen] {
        assert_eq!(observe(normal.as_ref(), state), normal);
        assert_eq!(observe(None, state), None);
    }

    // Thu nhỏ từ lúc đang phóng to: lần sau vẫn mở phóng to.
    let maximized = normal.map(|normal| Remembered {
        maximized: true,
        ..normal
    });
    assert_eq!(observe(maximized.as_ref(), &minimized), maximized);
}

#[test]
fn f23_a_broken_or_unwritable_file_opens_like_the_first_time() {
    // Ca 8.
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(FILE_NAME);
    let good = observe(None, &seen(&desktop(), 100.0, 80.0, 1400.0, 900.0)).unwrap();
    let mut zero = serde_json::to_value(&good).unwrap();
    zero["scale"] = 0.into();
    for content in ["", "{", "[]", "{\"x\":1}", &zero.to_string()] {
        fs::write(&path, content).unwrap();
        let memory = WindowMemory::load(root.path()).unwrap();
        assert_eq!(memory.current(), None, "{content}");
        assert_eq!(memory.save().map_err(|error| error.kind()), Ok(()));
    }

    // Số quá lớn nhưng hợp cú pháp vẫn mở được trong màn hình.
    let huge = Remembered {
        x: 1e300,
        y: -1e300,
        width: 1e300,
        ..good.clone()
    };
    assert_inside(&opened(Some(&huge), &[desktop()]));

    let missing = WindowMemory::load(&root.path().join("missing")).unwrap();
    assert_eq!(missing.current(), None);
    *missing.remembered.lock().unwrap() = Some(good);
    assert!(missing.save().is_err());
    // Lần sau vẫn thử ghi lại.
    assert!(missing.save().is_err());
}

#[test]
fn f23_saves_only_changes_and_reads_them_back() {
    // Ca 3: tệp ghi lúc đóng là tệp lần mở sau đọc; không để lại tệp tạm.
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(FILE_NAME);
    let memory = WindowMemory::load(root.path()).unwrap();
    memory.save().unwrap();
    assert!(!path.exists());

    let first = observe(None, &seen(&desktop(), 100.0, 80.0, 1400.0, 900.0));
    memory.remembered.lock().unwrap().clone_from(&first);
    memory.save().unwrap();
    assert_eq!(WindowMemory::load(root.path()).unwrap().current(), first);

    // Không đổi thì không ghi lại.
    fs::remove_file(&path).unwrap();
    memory.save().unwrap();
    assert!(!path.exists());

    let second = observe(None, &seen(&second(), 2100.0, 90.0, 1000.0, 700.0));
    memory.remembered.lock().unwrap().clone_from(&second);
    memory.save().unwrap();
    assert_eq!(WindowMemory::load(root.path()).unwrap().current(), second);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn f23_a_burst_of_changes_waits_for_one_quiet_period() {
    let ms = Duration::from_millis;
    let mut settling = Settling::default();
    assert!(settling.changed(ms(0)));
    assert_eq!(settling.remaining(ms(0)), Some(ms(500)));
    for now in [100, 200, 400] {
        assert!(!settling.changed(ms(now)));
    }
    assert_eq!(settling.remaining(ms(500)), Some(ms(400)));
    assert_eq!(settling.remaining(ms(899)), Some(ms(1)));
    assert_eq!(settling.remaining(ms(900)), None);
    // Tràng sau mở luồng chờ mới.
    assert!(settling.changed(ms(2000)));
}

#[test]
fn f23_closing_writes_what_is_remembered_without_blocking() {
    // Ca 3, 8: yêu cầu đóng ghi ngay; thiếu bộ nhớ (bộ thử dựng app riêng) hay ghi hỏng đều đi qua.
    let root = tempfile::tempdir().unwrap();
    let app = mock_builder()
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, MAIN_WINDOW, Default::default())
        .build()
        .unwrap();
    restore(&window);
    remember(app.handle());

    app.manage(WindowMemory::load(root.path()).unwrap());
    // Runtime giả không có màn hình: không đoán cỡ, giữ điều đã nhớ.
    restore(&window);
    let good = observe(None, &seen(&desktop(), 100.0, 80.0, 1400.0, 900.0));
    app.state::<WindowMemory>()
        .remembered
        .lock()
        .unwrap()
        .clone_from(&good);
    let window = Mutex::new(Some(window));
    app.run_return(move |app, event| {
        if matches!(event, RunEvent::Ready)
            && let Some(window) = window.lock().unwrap().take()
        {
            window.close().unwrap();
        }
        run_event(app, &event);
    });
    assert_eq!(WindowMemory::load(root.path()).unwrap().current(), good);
}
