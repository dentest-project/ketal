Feature: Create a fixture
  People allowed to write in a project create fixtures: named examples of its domain entities.
  The values of a fixture must conform to its entity, and every mistake is reported with where
  it was made.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string (format email); code: string? (pattern /^[a-z]+$/i, max length 4); born on: date?; age: integer? (min 18, max 130); balance: decimal? (precision 4, scale 2)"
    And the project "Rocket" has the domain entity "Passport" with the properties "number: string"
    And the project "Rocket" has the domain entity "Order" with the properties "total: integer" and the associations "customer: one Customer as orders: many; passport: eventually one Passport as order: one"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com"
    And the domain entity "Passport" has the fixture "P-1" with the values "number = 001"
    And the domain entity "Order" has the fixture "First order" with the values "total = 1" and the links "customer = Ada; passport = P-1"
    And the project "Shuttle" has the domain entity "Planet"

  Scenario: Creating a fixture
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket                                                                   |
      | entity          | Customer                                                                 |
      | name            | Grace                                                                    |
      | property values | email = grace@example.com; code = AbC; born on = 1906-12-09; age = 85; balance = 12.5 |
    Then the answer contains:
      | name                           | Grace                                           |
      | entity                         | Customer                                        |
      | property values' property      | email, code, born on, age, balance              |
      | property values' string value  | grace@example.com, AbC, 1906-12-09, nothing, nothing |
      | association values             | nothing                                         |

  Scenario: Creating a fixture linked to others
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project            | Rocket          |
      | entity             | Order           |
      | name               | Second order    |
      | property values    | total = 2       |
      | association values | customer = Ada  |
    And I want to list the project fixtures with:
      | project | Rocket |
    Then the answer lists:
      | name         | association values' target fixture |
      | Ada          | nothing                            |
      | First order  | Ada, P-1                           |
      | Second order | Ada                                |
      | P-1          | nothing                            |

  Scenario: Fixture names are unique within an entity
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket                  |
      | entity          | Customer                |
      | name            | Ada                     |
      | property values | email = ada@example.com |
    Then it fails because the domain fixture already exists

  Scenario: Values must have the type of their property
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket                                          |
      | entity          | Customer                                        |
      | name            | Grace                                           |
      | property values | email = 3; born on = 1906-02-30; age = "eighty" |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path     | message                                                                   |
      | propertyValues[0] | The "email" property expects a string value.                              |
      | propertyValues[1] | The "born on" property must contain a valid date formatted as YYYY-MM-DD. |
      | propertyValues[2] | The "age" property expects a integer value.                               |

  Scenario: Values must meet the constraints of their property
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket                                                         |
      | entity          | Customer                                                       |
      | name            | Grace                                                          |
      | property values | email = grace; code = ab-cde; age = 12; balance = 123.456      |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path     | message                                                     |
      | propertyValues[0] | The "email" property must match the "email" format.         |
      | propertyValues[1] | The "code" property must contain at most 4 characters.      |
      | propertyValues[1] | The "code" property must match the configured pattern.      |
      | propertyValues[2] | The "age" property is lower than the configured minimum.    |
      | propertyValues[3] | The "balance" property must contain at most 4 digits.       |
      | propertyValues[3] | The "balance" property must contain at most 2 decimal places. |

  Scenario: Required properties need a value
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket   |
      | entity          | Customer |
      | name            | Grace    |
      | property values | age = 40 |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path  | message                                |
      | propertyValues | The "email" property requires a value. |

  Scenario: Properties of other entities cannot be given
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket                                       |
      | entity          | Customer                                     |
      | name            | Grace                                        |
      | property values | email = grace@example.com; Order's total = 3 |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path              | message                                                            |
      | propertyValues[1].property | The "unknown" property is not defined on the instantiated entity. |

  Scenario: Associations follow their cardinalities
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project            | Rocket          |
      | entity             | Order           |
      | name               | Second order    |
      | property values    | total = 2       |
      | association values | passport = P-1  |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path    | message                                                                    |
      | associationValues | The "customer" association requires exactly one target fixture.           |
      | associationValues | The "passport" association cannot link more than one source fixture to "P-1". |

  Scenario: Associations link fixtures of their target entity
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project            | Rocket                         |
      | entity             | Order                          |
      | name               | Second order                   |
      | property values    | total = 2                      |
      | association values | customer = Ada; customer = Ada; passport = Ada |
    Then it fails because the domain fixture is invalid
    And the violations are:
      | property path                    | message                                                                 |
      | associationValues[1].targetFixture | The "customer" association can only link the same target fixture once. |
      | associationValues[2].targetFixture | The "passport" association can only target fixtures of "Passport".     |

  Scenario: The entity must belong to the project
    Given I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket  |
      | entity          | Planet  |
      | name            | Mars    |
      | property values | nothing |
    Then it fails because the domain entity does not exist

  Scenario: Members who may only read cannot create fixtures
    Given I am signed in as Bob
    When I want to create a fixture with:
      | project         | Rocket                    |
      | entity          | Customer                  |
      | name            | Grace                     |
      | property values | email = grace@example.com |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to create a fixture with:
      | project         | Rocket                    |
      | entity          | Customer                  |
      | name            | Grace                     |
      | property values | email = grace@example.com |
    Then it fails because the project is archived
