# A gateway made up for the test, with the Semtech UDP packet forwarder's protocol: it says it is
# there (PULL_DATA), then sends one uplink, a join request (PUSH_DATA). Prints "ok" when both are
# acknowledged.
#
#   udp-gateway.py <host> <port> <gateway id, 16 hex digits>
import base64, json, os, socket, sys

host, port, gateway = sys.argv[1], int(sys.argv[2]), bytes.fromhex(sys.argv[3])
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.settimeout(5)


def send(kind, ack, body=b""):
    token = os.urandom(2)
    s.sendto(bytes([2]) + token + bytes([kind]) + gateway + body, (host, port))
    answer = s.recv(64)
    if answer[:4] != bytes([2]) + token + bytes([ack]):
        sys.exit(f"no acknowledgement of {kind}: {answer.hex()}")


# A join request: MHDR, JoinEUI, DevEUI, DevNonce, MIC (23 bytes).
frame = bytes.fromhex("00" + "0102030405060708" + "1112131415161718" + "2122" + "31323334")
uplink = {"rxpk": [{"tmst": 1000, "chan": 0, "rfch": 0, "freq": 868.1, "stat": 1, "modu": "LORA",
                    "datr": "SF7BW125", "codr": "4/5", "rssi": -50, "lsnr": 9.5, "size": len(frame),
                    "data": base64.b64encode(frame).decode()}]}
send(2, 4)  # PULL_DATA, PULL_ACK
send(0, 1, json.dumps(uplink).encode())  # PUSH_DATA, PUSH_ACK
print("ok")
