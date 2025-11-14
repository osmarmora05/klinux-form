# K(ali)linux-form

This project is a simple form written in Rust using the [Dioxus](https://dioxuslabs.com/) framework. I used it as the basis for a lab in the _Seguridad Infórmatica_ class.

The lab consisted of sending data from a form hosted on an Ubuntu server and capturing that traffic from a client machine (initially Kali Linux, though I ultimately used NixOS) using Wireshark.

![form](./screenshots/form.png)

The main objective was to demonstrate the difference between **unencrypted traffic** and **SSL-encrypted traffic**, showing what information is visible and what becomes hidden.

The setup involved two machines:

- **Server (Ubuntu):** hosting and serving the form.
- **Client (NixOS):** capturing network traffic with Wireshark.

## Server

### Setup server

## Enable firewall

```sh
sudo ufw enable
sudo ufw allow 8080/tcp
```

## Run project

```sh
git clone https://github.com/osmarmora05/klinux-form
cd klinux-form
dx serve --addr 0.0.0.0 --port 8080 #  Make sure to use the server's IP and the same port to allow communication.
```

btw, to obtain HTTPS I used the [cloudflared](https://github.com/cloudflare/cloudflared) Tunnel client.

## Client

`NixOS`

```sh
nix-env -iA nixos.wireshark
```

Run Wireshark with permissions to access the network interface:

```sh
sudo wireshark &
```

## Some results from the lab

POST request sent from the form to the `/api/login` endpoint.

![red](./screenshots/red.png)

HTTP traffic captured with Wireshark.

![wireshark-http](./screenshots/wireshark-http.png).

HTTPS traffic captured with Wireshark.

![wireshark-https](./screenshots/wireshark-https.png)
