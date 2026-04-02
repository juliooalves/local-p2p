package main

import (
	"log"
	"net/http"
	"sync"
	"encoding/json"

	"github.com/gorilla/websocket"
)

var upgrader = websocket.Upgrader{
	ReadBufferSize:  1024,
	WriteBufferSize: 1024,
	// Always allow connections for MVP
	CheckOrigin: func(r *http.Request) bool { return true },
}

// PeerType identifies if connecting peer is a Host providing compute, or Client requesting it
type PeerType string

const (
	HostPeer   PeerType = "host"
	ClientPeer PeerType = "client"
)

type Client struct {
	ID   string
	Type PeerType
	Conn *websocket.Conn
	mu   sync.Mutex
}

type SignalingMessage struct {
	Type     string          `json:"type"`     // "register", "offer", "answer", "ice_candidate"
	TargetID string          `json:"target_id,omitempty"`
	SenderID string          `json:"sender_id,omitempty"`
	PeerType PeerType        `json:"peer_type,omitempty"`
	Payload  json.RawMessage `json:"payload,omitempty"`
}

var (
	clients   = make(map[string]*Client)
	clientsMu sync.Mutex
)

func handleConnections(w http.ResponseWriter, r *http.Request) {
	ws, err := upgrader.Upgrade(w, r, nil)
	if err != nil {
		log.Printf("Failed to upgrade connection: %v", err)
		return
	}
	defer ws.Close()

	var clientID string

	for {
		var msg SignalingMessage
		err := ws.ReadJSON(&msg)
		if err != nil {
			log.Printf("Error reading json/peer disconnected: %v", err)
			clientsMu.Lock()
			if clientID != "" {
			    delete(clients, clientID)
			    log.Printf("Peer %s disconnected", clientID)
			}
			clientsMu.Unlock()
			break
		}

		switch msg.Type {
		case "register":
			clientID = msg.SenderID
			clientsMu.Lock()
			clients[clientID] = &Client{
				ID:   clientID,
				Type: msg.PeerType,
				Conn: ws,
			}
			clientsMu.Unlock()
			log.Printf("Registered %s peer: %s", msg.PeerType, clientID)

		default:
			// Route message (offer, answer, ice_candidate) to target
			clientsMu.Lock()
			target, ok := clients[msg.TargetID]
			clientsMu.Unlock()

			if ok {
				target.mu.Lock()
				err := target.Conn.WriteJSON(msg)
				target.mu.Unlock()
				if err != nil {
					log.Printf("Failed to write to target %s: %v", msg.TargetID, err)
				}
			} else {
				log.Printf("Target %s not found for message type %s", msg.TargetID, msg.Type)
			}
		}
	}
}

func main() {
	http.HandleFunc("/ws", handleConnections)

	log.Println("Signaling server listening on :8080")
	if err := http.ListenAndServe(":8080", nil); err != nil {
		log.Fatalf("Server failed: %v", err)
	}
}
