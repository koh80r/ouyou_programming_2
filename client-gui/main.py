import flet as ft
import socket
import json
import threading

LISTEN_IP = "0.0.0.0"
LISTEN_PORT = 50006

def main(page: ft.Page):
    page.title = "Hourglass Pomodoro"
    page.window_width = 400
    page.window_height = 500
    page.theme_mode = ft.ThemeMode.DARK
    page.vertical_alignment = ft.MainAxisAlignment.CENTER

    timer_text = ft.Text("25:00", size=80, weight=ft.FontWeight.BOLD, color=ft.Colors.CYAN)
    mode_text = ft.Text("READY", size=30, color=ft.Colors.WHITE70)
    status_text = ft.Text("Waiting for server...", size=16, color=ft.Colors.GREY_500)

    page.add(
        ft.Column(
            [
                # ft.Icon(name="hourglass_empty", size=50, color=ft.Colors.AMBER),
                mode_text,
                timer_text,
                status_text,
            ],
            horizontal_alignment=ft.CrossAxisAlignment.CENTER,
        )
    )
    page.horizontal_alignment = ft.CrossAxisAlignment.CENTER

    def udp_listener():
        sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        sock.bind((LISTEN_IP, LISTEN_PORT))
        
        while True:
            try:
                data, addr = sock.recvfrom(1024)
                msg = json.loads(data.decode('utf-8'))
                
                mins, secs = divmod(msg['seconds_left'], 60)
                
                timer_text.value = f"{mins:02d}:{secs:02d}"
                mode_text.value = msg['mode'].upper()
                status_text.value = f"Server: {msg['state']} | {addr[0]}"
                
                timer_text.color = ft.Colors.CYAN if msg['mode'] == "work" else ft.colors.GREEN_ACCENT
                
                page.update()
            except Exception as e:
                print(f"Error: {e}")

    thread = threading.Thread(target=udp_listener, daemon=True)
    thread.start()

ft.app(target=main)
