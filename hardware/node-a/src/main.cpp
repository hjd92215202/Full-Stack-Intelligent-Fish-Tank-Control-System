#include <Arduino.h>
#include <WiFi.h>
#include <PubSubClient.h>
#include <OneWire.h>
#include <DallasTemperature.h>

// WiFi credentials
const char* SSID = "YOUR_SSID";
const char* PASSWORD = "YOUR_PASSWORD";
const char* MQTT_SERVER = "192.168.1.100";
const int MQTT_PORT = 1883;

// GPIO pins
const int TEMP_PIN = 4;
const int LEVEL_LOW_PIN = 32;
const int LEVEL_HIGH_PIN = 33;
const int PUMP_PIN = 13;

// Timing
const unsigned long HEARTBEAT_INTERVAL = 5000;
const unsigned long SENSOR_READ_INTERVAL = 1000;
unsigned long lastHeartbeat = 0;
unsigned long lastSensorRead = 0;

// Sensor state
float currentTemp = 0.0;
String currentLevel = "normal";
bool pumpActive = false;
bool autoMode = true;

// OneWire and Dallas Temperature
OneWire oneWire(TEMP_PIN);
DallasTemperature sensors(&oneWire);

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
    if (client.connect("NodeA")) {
      Serial.println("connected");
      client.subscribe("fishtank/command");
    } else {
      Serial.print("failed, rc=");
      Serial.print(client.state());
      Serial.println(" try again in 5 seconds");
      delay(5000);
    }
  }
}

void mqttCallback(char* topic, byte* payload, unsigned int length) {
  String message = "";
  for (unsigned int i = 0; i < length; i++) {
    message += (char)payload[i];
  }

  if (String(topic) == "fishtank/command") {
    if (message == "pump_force_off") {
      pumpActive = false;
      digitalWrite(PUMP_PIN, LOW);
      autoMode = false;
    } else if (message == "pump_force_on") {
      pumpActive = true;
      digitalWrite(PUMP_PIN, HIGH);
      autoMode = false;
    } else if (message == "auto_mode") {
      autoMode = true;
    }
  }
}

void readSensors() {
  // Read temperature
  sensors.requestTemperatures();
  currentTemp = sensors.getTempCByIndex(0);

  // Read water level sensors
  bool levelLow = !digitalRead(LEVEL_LOW_PIN);
  bool levelHigh = !digitalRead(LEVEL_HIGH_PIN);

  if (levelLow) {
    currentLevel = "low";
  } else if (levelHigh) {
    currentLevel = "high";
  } else {
    currentLevel = "normal";
  }

  // Autonomous water level control
  if (autoMode) {
    if (levelLow && !pumpActive) {
      pumpActive = true;
      digitalWrite(PUMP_PIN, HIGH);
    } else if (levelHigh && pumpActive) {
      pumpActive = false;
      digitalWrite(PUMP_PIN, LOW);
    }
  }
}

void publishState() {
  // Publish temperature
  char tempStr[8];
  dtostrf(currentTemp, 5, 2, tempStr);
  client.publish("fishtank/temp", tempStr);

  // Publish water level
  client.publish("fishtank/level", currentLevel.c_str());

  // Publish pump state
  client.publish("fishtank/pump/state", pumpActive ? "ON" : "OFF");

  // Publish heartbeat
  client.publish("fishtank/nodeA/heartbeat", String(millis()).c_str());
}

void setup() {
  Serial.begin(115200);
  delay(100);

  // Initialize pins
  pinMode(LEVEL_LOW_PIN, INPUT_PULLUP);
  pinMode(LEVEL_HIGH_PIN, INPUT_PULLUP);
  pinMode(PUMP_PIN, OUTPUT);
  digitalWrite(PUMP_PIN, LOW);

  // Initialize temperature sensor
  sensors.begin();

  // Setup WiFi and MQTT
  setupWiFi();
  client.setServer(MQTT_SERVER, MQTT_PORT);
  client.setCallback(mqttCallback);

  Serial.println("Node A initialized");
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

  // Read sensors periodically
  if (millis() - lastSensorRead >= SENSOR_READ_INTERVAL) {
    readSensors();
    lastSensorRead = millis();
  }

  // Publish state periodically
  if (millis() - lastHeartbeat >= HEARTBEAT_INTERVAL) {
    publishState();
    lastHeartbeat = millis();
  }

  delay(10);
}
