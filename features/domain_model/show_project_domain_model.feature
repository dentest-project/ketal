Feature: Show the domain model of a project
  People who may read a project see its domain model: its entities sorted by name, with their
  properties, their associations and the associations of other entities that target them.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Alice created the private project "Shuttle"
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string (format email, max length 100); nickname: string?"
    And the project "Rocket" has the domain entity "Order" with the properties "total: decimal (min 0, scale 2)" and the associations "customer: one Customer as orders: many"

  Scenario: The entities are listed by name
    Given I am signed in as Alice
    When I want to show the project domain model with:
      | project | Rocket |
    Then the answer lists:
      | name     | properties      | properties' nullable | associations | target associations | target associations' source entity |
      | Customer | email, nickname | no, yes              | nothing      | customer            | Order                              |
      | Order    | total           | no                   | customer     | nothing             | nothing                            |

  Scenario: The properties show their type and constraints
    Given I am signed in as Alice
    When I want to show the project domain model with:
      | project | Rocket |
    Then the answer lists:
      | name     | properties' type | properties' constraints' kind | properties' constraints' integer value | properties' constraints' decimal value |
      | Customer | string, string   | format, max length, nothing   | nothing, 100, nothing                  | nothing, nothing, nothing              |
      | Order    | decimal          | min, scale                    | nothing, 2                             | 0, nothing                             |

  Scenario: The associations show both of their sides
    Given I am signed in as Alice
    When I want to show the project domain model with:
      | project | Rocket |
    Then the answer lists:
      | name     | associations' source cardinality | associations' target entity | associations' target name | associations' target cardinality |
      | Customer | nothing                          | nothing                     | nothing                   | nothing                          |
      | Order    | one                              | Customer                    | orders                    | many                             |

  Scenario: Anyone may read the domain model of a public project
    Given I am not signed in
    When I want to show the project domain model with:
      | project | Rocket |
    Then the answer lists:
      | name     |
      | Customer |
      | Order    |

  Scenario: Projects without a domain model
    Given I am signed in as Alice
    When I want to show the project domain model with:
      | project | Shuttle |
    Then the answer lists nothing

  Scenario: People who may not read the project
    Given I am signed in as Bob
    When I want to show the project domain model with:
      | project | Shuttle |
    Then it fails because I am not allowed to read the project
