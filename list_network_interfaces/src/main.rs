use pnet::datalink;

fn main() {
    println!("Network Interfaces");
    println!("================================>");
    println!();

    print_interfaces();

    print_interface_fields();
}

fn print_interfaces() {
    for interface in datalink::interfaces() {
        println!("=========================>");
        // Displayトレイトでの表示  
        println!("{}", interface);

        println!("================");

        // Debugトレイトでの表示  
        println!("{:?}", interface);
        println!("<=========================");
    }
}

fn print_interface_fields() {
    for interface in datalink::interfaces() {
        println!("=========================>");

        // インタフェース名
        println!("Name: {:?}", interface.name);

        // インターフェースの説明
        println!("Description: {:?}", interface.description);

        // MACアドレスがあれば、そのMACアドレスを表示
        match interface.mac {
            Some(mac) => println!("MAC: {:?}", mac),
            None => println!("Macアドレスはありません"),
        }

        // IPアドレスがあれば、そのIPアドレスの一覧を表示
        if interface.ips.is_empty() {
            println!("IPアドレスがありません")
        } else {
            // 所有権の移動を防ぐため、interfaceに `&` を使って参照だけを使う
            for ip in &interface.ips {
                println!("IP: {:?}", ip);
            }
        }
        // インタフェースの状態
        println!("Status: {}", if interface.is_up() { "UP" } else { "DOWN" });

        // ループバックインタフェースかどうかを確認
        println!("Loopback: {}", if interface.is_loopback() { "YES" } else { "NO" });

        // ブロードキャストに対応しているか
        println!("Broadcast: {}", if interface.is_broadcast() { "YES" } else { "NO" });

        // マルチキャストに対応しているか
        println!("Multicast: {}", if interface.is_multicast() { "YES" } else { "NO" });

        // P2Pに対応しているか
        println!("P2P: {}", if interface.is_point_to_point() { "YES" } else { "NO" });

        println!("<=========================");
    }
}