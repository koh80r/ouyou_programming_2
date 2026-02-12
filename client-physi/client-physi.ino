#include <WiFi.h>
#include <WiFiUdp.h>
#include <MPU6050_tockn.h>
#include <Wire.h>


const char* ssid = "*****"; // 一応消しときます
const char* password = "****"; // ここも
const char* server_ip = "192.168.11.19";
const int server_port = 50005;

const int THRESHOLD = 0.8;


WiFiUDP udp;
MPU6050 mpu6050(Wire);

enum e_orient { ORIENT_UP, ORIENT_DOWN, ORIENT_NONE };
e_orient m_orient_previous = ORIENT_NONE;

void setup() {
  Serial.begin(115200);
  Wire.begin();
  mpu6050.begin();
  mpu6050.calcGyroOffsets(true);

  WiFi.begin(ssid, password);
  while (WiFi.status() != WL_CONNECTED) { delay(500); Serial.print("."); }
  Serial.println("\nWiFi Connected");
}

void command_send_flip() {
  udp.beginPacket(server_ip, server_port);
  udp.print("{\"cmd\":\"flip\"}");
  udp.endPacket();
  Serial.println("Flip command sent!");
}

void loop() {
  mpu6050.update();

  // debug
  // Serial.print("x: " + String(mpu6050.getAccX()));
  // Serial.print(", y: " + String(mpu6050.getAccY()));
  // Serial.println(", z: " + String(mpu6050.getAccZ()));
  
  // ---> Y axis
  float _measured = mpu6050.getAccY();
  e_orient _orient_current = m_orient_previous;

  if (_measured > THRESHOLD) {
    _orient_current = ORIENT_UP;
  } else if (_measured < -THRESHOLD) {
    _orient_current = ORIENT_DOWN;
  }


  if (_orient_current != m_orient_previous && _orient_current != ORIENT_NONE) {

    if (m_orient_previous != ORIENT_NONE) {
      command_send_flip();
    }

    m_orient_previous = _orient_current;
    
    Serial.print("Orientation changed to: ");
    Serial.println(_orient_current == ORIENT_UP ? "UP" : "DOWN");
  }

  delay(100);
}
