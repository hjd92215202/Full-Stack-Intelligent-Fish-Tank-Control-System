#include <Arduino.h>
#include <WiFi.h>
#include <PubSubClient.h>

// WiFi credentials
const char* SSID = "YOUR_SSID";
const char* PASSWORD = "YOUR_PASSWORD";
const char* MQTT_SERVER = "192.168.1.100";
const int MQTT_PORT = 1883;

// GPIO pins
const int EXTREME_HIGH_PIN = 32;
const int RELAY_PIN = 26;
const int BUZZER_PIN = 27;

// Timing
const unsigned long HEARTBEAT_INTERVAL = 5000;
const unsigned long SENSOR_READ_INTERVAL = 500;
const unsigned long NODE_A_TIMEOUT = 30000;
unsigned long lastHeartbeat = 0;
unsigned long lastSensorRead = 0;
unsigned long lastNodeAHeartbeat = 0;

// State
bool extremeHighDetected = false;
bool relayActive = false;
bool buzzerActive = false;
String lastLevel = "normal";

// MQTT
WiFiClient espClient;
PubSubClient client(espClient);

void setupWiFi() {
  delay(10);
  Serial.println("\n\nStarting WiFi connection...");
  WiFi.mode(WIFI_STA);
  WiFi.begin(SSID, PASSWORD);

  int attempts = 0;
  while (WiFi.status() != WL_CONNECTED && attempts < 20) {
    delay(500);
    Serial.print(".");
    attempts++;
  }

  if (WiFi.status() == WL_CONNECTED) {
    Serial.println("\nWiFi connected");
    Serial.println(WiFi.localIP());
  } else {
    Serial.println("\nWiFi connection failed - will retry");
  }
}

void reconnectMQTT() {
  while (!client.connected()) {
    Serial.print("Attempting MQTT connection...");
    if (client.connect("NodeB")) {
      Serial.println("connected");
      client.subscribe("fishtank/level");
      client.subscribe("fishtank/nodeA/heartbeat");
    } else {
      Serial.print("failed, rc=");
      Serial.print(client.state());
      Serial.println(" try again in 5 seconds");
      delay(5000);
    }
  }
}

void activateSafety() {
  if (!relayActive) {
    Serial.println("SAFETY OVERRIDE: Activating relay and buzzer");
    digitalWrite(RELAY_PIN, HIGH);
    digitalWrite(BUZZER_PIN, HIGH);
    relayActive = true;
    buzzerActive = true;
  }
}

void deactivateSafety() {
  if (relayActive) {
    Serial.println("Safety condition cleared: Deactivating relay and buzzer");
    digitalWrite(RELAY_PIN, LOW);
    digitalWrite(BUZZER_PIN, LOW);
    relayActive = false;
    buzzerActive = false;
  }
}

void mqttCallback(char* topic, byte* payload, unsigned int length) {
  String message = "";
  for (unsigned int i = 0; i < length; i++) {
    message += (char)payload[i];
  }

  if (String(topic) == "fishtank/level") {
    lastLevel = message;
    Serial.print("Level update: ");
    Serial.println(lastLevel);
  } else if (String(topic) == "fishtank/nodeA/heartbeat") {
    lastNodeAHeartbeat = millis();
    Serial.println("Node A heartbeat received");
  }
}

void checkSafety() {
  // Check extreme high water sensor
  extremeHighDetected = !digitalRead(EXTREME_HIGH_PIN);

  // Check Node A timeout
  unsigned long timeSinceLastHeartbeat = millis() - lastNodeAHeartbeat;
  bool nodeAOffline = timeSinceLastHeartbeat > NODE_A_TIMEOUT;

  // Check if level is critical (from MQTT)
  bool levelCritical = (lastLevel == "critical");

  // Activate safety if any condition is met
  if (extremeHighDetected || nodeAOffline || levelCritical) {
    activateSafety();
  } else {
    deactivateSafety();
  }

  // Debug output
  if (extremeHighDetected) {
    Serial.println("WARNING: Extreme high water detected!");
  }
  if (nodeAOffline) {
    Serial.print("WARNING: Node A offline for ");
    Serial.print(timeSinceLastHeartbeat);
    Serial.println("ms");
  }
}

void publishHeartbeat() {
  client.publish("fishtank/nodeB/heartbeat", String(millis()).c_str());
}

void setup() {
  Serial.begin(115200);
  delay(100);

  // Initialize pins
  pinMode(EXTREME_HIGH_PIN, INPUT_PULLUP);
  pinMode(RELAY_PIN, OUTPUT);
  pinMode(BUZZER_PIN, OUTPUT);
  digitalWrite(RELAY_PIN, LOW);
  digitalWrite(BUZZER_PIN, LOW);

  // Setup WiFi and MQTT
  setupWiFi();
  client.setServer(MQTT_SERVER, MQTT_PORT);
  client.setCallback(mqttCallback);

  // Initialize heartbeat timer
  lastNodeAHeartbeat = millis();

  Serial.println("Node B initialized");
}

void loop() {
  // Reconnect WiFi if needed
  if (WiFi.status() != WL_CONNECTED) {
    setupWiFi();
  }

  // Reconnect MQTT if needed
  if (!client.connected()) {
    reconnectMQTT();
  }
  client.loop();

  // Check safety conditions periodically
  if (millis() - lastSensorRead >= SENSOR_READ_INTERVAL) {
    checkSafety();
    lastSensorRead = millis();
  }

  // Publish heartbeat periodically
  if (millis() - lastHeartbeat >= HEARTBEAT_INTERVAL) {
    publishHeartbeat();
    lastHeartbeat = millis();
  }

  delay(10);
}
