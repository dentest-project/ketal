Feature: Create a domain entity
  People allowed to write in a project add entities to its domain model. An entity has
  properties, whose constraints must suit their type, and associations to other entities of
  the project. Every mistake is reported with where it was made.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the domain entity "Customer"
    And the project "Shuttle" has the domain entity "Planet"

  Scenario: Creating an entity
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                                   |
      | name         | Order                                                    |
      | description  | What a customer buys                                     |
      | properties   | reference: string (pattern /^[A-Z]+$/i); paid on: date? |
      | associations | customer: one Customer as orders: many                   |
    Then the answer contains:
      | name                          | Order                |
      | description                   | What a customer buys |
      | properties                    | reference, paid on   |
      | properties' nullable          | no, yes              |
      | associations                  | customer             |
      | associations' source entity   | Order                |
      | associations' target entity   | Customer             |
      | target associations           | nothing              |

  Scenario: The new entity is part of the domain model
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                 |
      | name         | Order                                  |
      | properties   | nothing                                |
      | associations | customer: one Customer as orders: many |
    And I want to show the project domain model with:
      | project | Rocket |
    Then the answer lists:
      | name     | target associations |
      | Customer | customer            |
      | Order    | nothing             |

  Scenario: Entity names are unique within a project
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket   |
      | name         | Customer |
      | properties   | nothing  |
      | associations | nothing  |
    Then it fails because the domain entity already exists

  Scenario: Member names are unique within an entity
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                     |
      | name         | Order                                      |
      | properties   | customer: string; total: integer           |
      | associations | customer: one Customer as orders: many     |
    Then it fails because the domain entity is invalid
    And the violations are:
      | property path              | message                                              |
      | associations[0].sourceName | A member name must be unique within a domain entity. |

  Scenario: Constraints must suit the type of their property
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                                                    |
      | name         | Order                                                                     |
      | properties   | quantity: integer (min length 2); code: string (max length 5, max length 6) |
      | associations | nothing                                                                   |
    Then it fails because the domain entity is invalid
    And the violations are:
      | property path                        | message                                                         |
      | properties[0].constraints[0].kind    | This constraint is not allowed for the selected property type. |
      | properties[1].constraints[1].kind    | A constraint kind can only be used once on the same property.  |

  Scenario: Constraints must be consistent
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                                                   |
      | name         | Order                                                                    |
      | properties   | code: string (min length 5, max length 2); quantity: integer (min 3, max 1) |
      | associations | nothing                                                                  |
    Then it fails because the domain entity is invalid
    And the violations are:
      | property path            | message                                    |
      | properties[0].constraints | The property constraints are inconsistent. |
      | properties[1].constraints | The property constraints are inconsistent. |

  Scenario: Temporal limits must be valid dates and times
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                                                      |
      | name         | Order                                                                       |
      | properties   | paid on: date (min 2026-13-01); paid at: datetime (max 2026-12-12 18:00) |
      | associations | nothing                                                                     |
    Then it fails because the domain entity is invalid
    And the violations are:
      | property path                            | message                                   |
      | properties[0].constraints[0].stringValue | This constraint value is not a valid date. |

  Scenario: Associations link entities of the same project
    Given I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket                                  |
      | name         | Order                                   |
      | properties   | nothing                                 |
      | associations | planet: one Planet as orders: many      |
    Then it fails because the domain entity is invalid
    And the violations are:
      | property path                | message                                                         |
      | associations[0].targetEntity | A domain association must link entities from the same project. |

  Scenario: Members who may only read cannot change the domain model
    Given I am signed in as Bob
    When I want to create a domain entity with:
      | project      | Rocket  |
      | name         | Order   |
      | properties   | nothing |
      | associations | nothing |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to create a domain entity with:
      | project      | Rocket  |
      | name         | Order   |
      | properties   | nothing |
      | associations | nothing |
    Then it fails because the project is archived
